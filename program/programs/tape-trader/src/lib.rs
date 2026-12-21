//! Tape Trader — Solana Blitz v11 ("Play the Market").
//! 60-second SOL/BTC up-or-down rounds, devnet points only (no real-money gambling).
//!
//! MagicBlock flow:
//!   1. `initialize_player` on Solana devnet base layer (score/streak PDA).
//!   2. `delegate` the player PDA to an Ephemeral Rollup (gasless, fast taps).
//!   3. `start_round` / `settle_round` execute on the ER, signed by a session key
//!      so the player wallet is not prompted every tap.
//!   4. `commit` / `commit_and_undelegate` sync score+streak back to base layer.
//!   5. Tape-card draw on win streaks: `last_tape` field reserved for the
//!      MagicBlock VRF draw (request + authenticated callback). VRF wiring is
//!      the next milestone; the web demo draws locally and says so.
//!
//! Prices: entry/settle prices are supplied by the client from the Pyth Hermes
//! oracle feed and recorded on-chain for transparency. Devnet points have no
//! monetary value; a mainnet version must verify Pyth price updates on-chain
//! (PriceUpdateV2) instead of trusting client-supplied values.

use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral};
use ephemeral_rollups_sdk::cpi::DelegationProgram;
use ephemeral_rollups_sdk::ephem::MagicIntentBundleBuilder;

declare_id!("TapeTrader1111111111111111111111111111111111");

pub const ROUND_SECS: i64 = 60;
pub const WIN_POINTS: u64 = 100;
pub const LOSS_POINTS: u64 = 25;

#[ephemeral]
#[program]
pub mod tape_trader {
    use super::*;

    pub fn initialize_player(ctx: Context<InitializePlayer>, session_key: Pubkey) -> Result<()> {
        let p = &mut ctx.accounts.player;
        p.authority = ctx.accounts.authority.key();
        p.session_key = session_key;
        p.score = 0;
        p.streak = 0;
        p.rounds = 0;
        p.wins = 0;
        p.active_round = None;
        p.last_tape = 0;
        p.bump = ctx.bumps.player;
        Ok(())
    }

    /// Delegate the player PDA to the Ephemeral Rollup (called on base layer).
    #[delegate]
    pub fn delegate(ctx: Context<Delegate>) -> Result<()> {
        Ok(())
    }

    /// Start a round on the ER. `asset`: 0 = SOL, 1 = BTC. `side_up`: true = UP.
    /// `entry_price_e8`: Pyth price scaled by 1e8.
    pub fn start_round(
        ctx: Context<PlayRound>,
        asset: u8,
        side_up: bool,
        entry_price_e8: i64,
    ) -> Result<()> {
        let p = &mut ctx.accounts.player;
        require!(p.active_round.is_none(), TapeError::RoundActive);
        require!(asset <= 1, TapeError::BadAsset);
        require!(entry_price_e8 > 0, TapeError::BadPrice);
        p.active_round = Some(Round {
            asset,
            side_up,
            entry_price_e8,
            started_at: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    /// Settle after ROUND_SECS on the ER against the Pyth settle price.
    pub fn settle_round(ctx: Context<PlayRound>, settle_price_e8: i64) -> Result<()> {
        let p = &mut ctx.accounts.player;
        let round = p.active_round.ok_or(TapeError::NoRound)?;
        let now = Clock::get()?.unix_timestamp;
        require!(now >= round.started_at + ROUND_SECS, TapeError::TooEarly);
        require!(settle_price_e8 > 0, TapeError::BadPrice);

        let moved = settle_price_e8 - round.entry_price_e8;
        let won = (round.side_up && moved > 0) || (!round.side_up && moved < 0);
        p.rounds += 1;
        if moved == 0 {
            // Flat: no score change, streak kept.
        } else if won {
            p.wins += 1;
            p.streak += 1;
            p.score += WIN_POINTS + (p.streak as u64) * 10;
        } else {
            p.streak = 0;
            p.score = p.score.saturating_sub(LOSS_POINTS);
        }
        p.active_round = None;
        emit!(RoundSettled {
            player: p.authority,
            asset: round.asset,
            side_up: round.side_up,
            entry_price_e8: round.entry_price_e8,
            settle_price_e8,
            won,
            score: p.score,
            streak: p.streak,
        });
        Ok(())
    }

    /// Commit ER state back to base layer without undelegating (called on ER).
    #[commit]
    pub fn commit(ctx: Context<Commit>) -> Result<()> {
        MagicIntentBundleBuilder::new(
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit(&[ctx.accounts.player.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }

    /// Commit and undelegate back to base layer (called on ER).
    #[commit]
    pub fn commit_and_undelegate(ctx: Context<Commit>) -> Result<()> {
        MagicIntentBundleBuilder::new(
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.player.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = 8 + Player::SIZE,
        seeds = [b"player", authority.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Delegate<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: delegated PDA, validated by seeds + delegation program CPI.
    #[account(mut, seeds = [b"player", payer.key().as_ref()], bump)]
    pub player: AccountInfo<'info>,
    pub delegation_program: Program<'info, DelegationProgram>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct PlayRound<'info> {
    /// Session key signer (no wallet popup per tap). Must match player.session_key
    /// or be the authority itself.
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"player", player.authority.as_ref()],
        bump = player.bump,
        constraint = signer.key() == player.session_key || signer.key() == player.authority @ TapeError::BadSessionKey
    )]
    pub player: Account<'info, Player>,
}

#[derive(Accounts)]
pub struct Commit<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [b"player", player.authority.as_ref()], bump = player.bump)]
    pub player: Account<'info, Player>,
    /// CHECK: MagicBlock magic context account.
    #[account(mut)]
    pub magic_context: AccountInfo<'info>,
    /// CHECK: MagicBlock magic program.
    pub magic_program: AccountInfo<'info>,
}

#[account]
pub struct Player {
    pub authority: Pubkey,
    pub session_key: Pubkey,
    pub score: u64,
    pub streak: u32,
    pub rounds: u32,
    pub wins: u32,
    pub active_round: Option<Round>,
    pub last_tape: u8,
    pub bump: u8,
}
impl Player {
    pub const SIZE: usize = 32 + 32 + 8 + 4 + 4 + 4 + (1 + Round::SIZE) + 1 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy)]
pub struct Round {
    pub asset: u8,
    pub side_up: bool,
    pub entry_price_e8: i64,
    pub started_at: i64,
}
impl Round {
    pub const SIZE: usize = 1 + 1 + 8 + 8;
}

#[event]
pub struct RoundSettled {
    pub player: Pubkey,
    pub asset: u8,
    pub side_up: bool,
    pub entry_price_e8: i64,
    pub settle_price_e8: i64,
    pub won: bool,
    pub score: u64,
    pub streak: u32,
}

#[error_code]
pub enum TapeError {
    #[msg("A round is already active")]
    RoundActive,
    #[msg("No active round")]
    NoRound,
    #[msg("Round has not finished yet")]
    TooEarly,
    #[msg("Unknown asset")]
    BadAsset,
    #[msg("Invalid price")]
    BadPrice,
    #[msg("Signer is not the session key or authority")]
    BadSessionKey,
}
