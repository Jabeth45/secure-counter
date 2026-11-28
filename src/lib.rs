use anchor_lang::prelude::*;

// This is the program's public key. Solana Playground updates it when you build.
// Keep the value that is already in your file.
declare_id!("EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ");

/// Secure Counter
/// A counter that only its owner (the "authority") can change.
#[program]
pub mod secure_counter {
    use super::*;

    /// Creates the counter, saves the signer as its owner and starts at 0.
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        counter.authority = ctx.accounts.authority.key();
        counter.count = 0;
        Ok(())
    }

    /// Adds 1 to the counter. Only the owner can call this.
    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        let counter = &mut ctx.accounts.counter;
        // checked_add returns an error on overflow instead of wrapping around.
        counter.count = counter.count.checked_add(1).ok_or(CounterError::Overflow)?;
        msg!("Counter is now {}", counter.count);
        Ok(())
    }

    /// Sets the counter back to 0. Only the owner can call this.
    /// (Added during the hackathon.)
    pub fn reset(ctx: Context<Reset>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        msg!("Counter reset by the authority");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    // 8 bytes for Anchor's account discriminator + the size of Counter.
    #[account(init, payer = authority, space = 8 + Counter::INIT_SPACE)]
    pub counter: Account<'info, Counter>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    // has_one: the authority stored in the counter must equal the signer below.
    #[account(mut, has_one = authority @ CounterError::Unauthorized)]
    pub counter: Account<'info, Counter>,
    // Signer: this account must sign the transaction.
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct Reset<'info> {
    #[account(mut, has_one = authority @ CounterError::Unauthorized)]
    pub counter: Account<'info, Counter>,
    pub authority: Signer<'info>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub authority: Pubkey,
    pub count: u64,
}

#[error_code]
pub enum CounterError {
    #[msg("Only the authority can change this counter")]
    Unauthorized,
    #[msg("Counter overflow")]
    Overflow,
}
