//! Mint Token Program
//!
//! This anchor program allows the user to create and mint custom tokens with metadata support.
//!
//! ## Features
//!
//! - **Token Creation**: Create new SPL Tokens with custom metadata (name, symbol, URI)
//! - **Associated Token Account**: Automatic cration and management of associated token accounts
//! - **Authority Management**: Configurable mint and freeze authorities
//!
//! ## Program Architecture
//!
//! The program consists of 2 main instructons:
//! 1. `create_token` - Creates a new token mint with metadata
//! 2. `mint_token` - Mints tokens to a recipients's ATA

use anchor_lang::prelude::*;

pub mod instructions;
use instructions::*;

declare_id!("9zQTakK4uvLVEYYqUBBAmtojgwXoQW6WkzNUhkQrUYE9");

#[program]
pub mod mint_tokens {
    use super::*;

    /// Creates a new token mint with associated metatdata
    ///
    /// This instruction initializes a new SPL Token mint and creates its metadata
    /// account. The token is created with 9 decimal places and the caller becomes
    /// both the mint authority and freeze authority.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    /// * `token_name` - The display name for the token
    /// * `token_symbol` - The token symbol
    /// * `token_uri` - URI pointing to token metadata (image, desc., etc.)
    ///
    /// # Accounts Required
    ///
    /// * `payer` - The account paying for account creation and rent
    /// * `mint_account` - The new token mint account to be created
    /// * `metadata_account` - PDA for storing token metadata
    /// * `token_program` - SPL Token Program
    /// * `token_metadata_program` - Token Metadata Program
    /// * `system_program` - Solana system program
    /// * `rent` - Rent sysvar for rent cal.
    pub fn create_token(
        ctx: Context<CreateToken>,
        token_name: String,
        token_symbol: String,
        token_uri: String,
    ) -> Result<()> {
        create::create_token(ctx, token_name, token_symbol, token_uri)
    }

    /// Mint tokens to a recipient's ATA
    ///
    /// This instruction mints the specified amount of tokens to the recipient's
    /// ATA, if the token account doesn't exist - it will create automatically.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all the required accounts
    /// * `amount` - The amount of tokens to mint (in base units, before decimals)
    ///
    /// # Accounts Required
    ///
    /// * `mint_authority` - The authority authorized to mint tokens
    /// * `recipient` - The recipient of the minted tokens
    /// * `mint_account` - The token mint account
    /// * `associated_token_account` - The recipient's ATA
    /// * `associated_token_program` - Associated Token Program
    /// * `token_program` - SPL Token Program
    /// * `system_program` - Solana System Program
    pub fn mint_token(ctx: Context<MintToken>, amount: u64) -> Result<()> {
        mint::mint_token(ctx, amount)
    }
}
