//! # Token Minting Instruction
//!
//! This module handles minting tokens to recipients' associated token accounts.
//! It provides a convenient way to mint tokens while automatically managing
//! the creation of associated token accounts when needed.
//!
//! ## Process Flow
//!
//! 1. Validate mint authority
//! 2. Create associated token account if it doesn't exist
//! 3. Mint the specified amount of tokens
//! 4. Scale amount by token decimals
//!
//! ## Associated Token Accounts
//!
//! Uses the Associated Token program to automatically create token accounts
//! for recipients. This eliminates the need for manual token account management
//! and reduces the complexity for end users.
//!
//! ## Amount Scaling
//!
//! The `amount` parameter represents whole tokens (pre-decimal scaling).
/// For a token with 9 decimals, minting 100 tokens would result in
/// 100 * 10^9 base units being minted.
use {
    anchor_lang::prelude::*,
    anchor_spl::{
        associated_token::AssociatedToken,
        token::{mint_to, Mint, MintTo, Token, TokenAccount},
    },
};

/// Account validation struct for token minting.
///
/// This struct defines all accounts required for minting tokens and includes
/// validation to ensure only authorized minting and proper account setup.
#[derive(Accounts)]
pub struct MintToken<'info> {
    /// The authority authorized to mint tokens for this mint.
    /// Must be a signer and match the mint account's configured authority
    #[account(mut)]
    pub mint_authority: Signer<'info>,

    /// The recipient who will recieve the minted tokens.
    /// This account will own the ATA
    pub recipient: SystemAccount<'info>,

    /// The token mint account from which the tokens will be minted.
    /// Must be mutable since the supply will change
    #[account(mut)]
    pub mint_account: Account<'info, Mint>,

    /// The recipient's ATA
    ///
    /// This account holds the recipient's token balance, if it doesn't exist - it will be created automatically by the Associated Token Program.
    ///
    /// # Account Constraints
    /// - Uses `init_if_needed` to create the account if missing
    /// - Payer is the `mint_authority`
    /// - Linked to correct mint and authority
    #[account(
        init_if_needed,
        payer = mint_authority,
        associated_token::mint = mint_account,
        associated_token::authority = recipient,
    )]
    pub associated_token_account: Account<'info, TokenAccount>,

    /// The Associated Token program.
    /// Required for automatic associated token account creation.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// The SPL Token program.
    /// Required for the actual token minting operation.
    pub token_program: Program<'info, Token>,

    /// The Solana System program.
    /// Required for account creation when initializing token accounts.
    pub system_program: Program<'info, System>,
}

/// Mint tokens to a recipient's ATA
///
/// This function mints the specified amount of tokens, automatically scaling
/// by the token's decimal's places. If the recipient doesn't hv an ATA, it will
/// be created automatically.
///
/// # Arguments
///
/// `ctx` - The instruction context containing all validated accounts
/// `amount` - The amount of tokens to mint (in whole tokens)
///
/// # Amount Calculation
///
/// The final amount minted is calculated as:
/// ```rust
/// actual_amount = amount * 10^(mint_account.decimals)
/// ```
///
/// For example, with 9 decimals:
/// - `amount = 100` results in `100 * 10^9 = 100_000_000_000` base units
///
pub fn mint_token(ctx: Context<MintToken>, amount: u64) -> Result<()> {
    msg!("Minting tokens to associated token account...");
    msg!("Mint: {}", &ctx.accounts.mint_account.key());
    msg!(
        "Token Address: {}",
        &ctx.accounts.associated_token_account.key()
    );

    // Perform CPI to SPL Token program to mint tokens
    mint_to(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint_account.to_account_info(),
                to: ctx.accounts.associated_token_account.to_account_info(),
                authority: ctx.accounts.mint_authority.to_account_info(),
            },
        ),
        // Scale amount by token decimals
        amount * 10u64.pow(ctx.accounts.mint_account.decimals as u32),
    )?;

    msg!("Token minted successfully.");

    Ok(())
}
