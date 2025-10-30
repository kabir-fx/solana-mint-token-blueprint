//! # Token Creation Instruction
//!
//! This module handles the creation logic of new tokens with metadata support.
//!
//! ## Process Flow
//!
//! 1. Initialize a new SPL token mint account
//! 2. Create a metadata account
//! 3. Set the caller as both mint and the freeze authority
//!
//! ## Metadata Standard
//!
//! Uses Token Metadata v3 with DataV2 structure:
//! - Token name and symbol
//! - URI pointing to off-chain metadata
//! - Creator information (optional)
//! - Collection information (optional)
//! - Usage restrictions (optional)

use {
    anchor_lang::prelude::*,
    anchor_spl::{
        metadata::{
            create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
            CreateMetadataAccountsV3, Metadata,
        },
        token::{Mint, Token},
    },
};

/// Account validation struct for token creation
///
/// This struct defines all the accounts required for creating a new token
#[derive(Accounts)]
pub struct CreateToken<'info> {
    /// The account that will pay for all account cration and rent costs.
    /// Must be a signer to authorize the transaction
    #[account(mut)]
    pub payer: Signer<'info>,

    /// The new token mint account to be created
    #[account(
        // Account must not exist
        init,

        payer = payer,

        // 9 decimals for the token
        mint::decimals = 9,

        // Mint auithority set to payer (signer)
        mint::authority = payer.key(),

        // Freeze auithority set to payer (signer)
        mint::freeze_authority = payer.key(),
    )]
    pub mint_account: Account<'info, Mint>,

    /// The metadata account for storing token information.
    ///
    /// The is the PDA owned by the Token Metadata Program. It stores the
    /// token's name, symbol and other metadata. Uses `UncheckedAccount`
    /// because the account is owned by the Token Metadata program,
    /// not this program. The address is validated through PDA derivation.
    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), mint_account.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key(),
    )]
    /// CHECK: Validate address by deriving pda
    pub metadata_account: UncheckedAccount<'info>,

    /// The SPL Token Program
    /// Required for mint account initialization
    pub token_program: Program<'info, Token>,

    /// The Token Metadata program.
    /// Required for creating and managing token metadata.
    pub token_metadata_program: Program<'info, Metadata>,

    /// The Solana System program.
    /// Required for account creation and rent payments.
    pub system_program: Program<'info, System>,

    /// The Rent sysvar.
    /// Provides rent calculation information for account creation.
    pub rent: Sysvar<'info, Rent>,
}

/// Creates a new token mint with assoicated metadata
///
/// This function performs a Cross-Program Invocaton (CPI) to the Token
/// Metadata program to create comprehensive token metadata.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all validated accounts
/// * `token_name` - The human-readable name of the token
/// * `token_symbol` - The token's ticker symbol (e.g., "SOL", "USDC")
/// * `token_uri` - URI pointing to off-chain metadata (JSON with image, description, etc.)
///
/// # Metadata Configuration
///
/// The created metadata includes:
/// - Name and symbol as provided
/// - URI for off-chain metadata
/// - Zero seller fee basis points (no royalties)
/// - No creators specified
/// - Not part of a collection
/// - No usage restrictions
/// - Token is mutable (can be updated)
/// - No update authority (metadata is locked)
pub fn create_token(
    ctx: Context<CreateToken>,
    token_name: String,
    token_symbol: String,
    token_uri: String,
) -> Result<()> {
    msg!("Creating metadata account");

    // Perform CPI to Metaplex Token Metadata program to create metadata
    create_metadata_accounts_v3(
        CpiContext::new(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata_account.to_account_info(),
                mint: ctx.accounts.mint_account.to_account_info(),
                mint_authority: ctx.accounts.payer.to_account_info(),
                update_authority: ctx.accounts.payer.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
        ),
        DataV2 {
            name: token_name,
            symbol: token_symbol,
            uri: token_uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        },
        // is_mutable
        false,
        // update_authority_is_signer
        true,
        // collection_details
        None,
    )?;

    msg!("Token created successfully!!");

    Ok(())
}
