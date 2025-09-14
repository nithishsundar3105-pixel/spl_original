use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount, mint_to, MintTo, transfer ,Transfer, burn, Burn};
use anchor_spl::associated_token::AssociatedToken;






declare_id!("3KZ2quRzN4s8tKv7y6CcPpBiLgHXUCKSLy999bhqi2yh");

#[program]
pub mod spl_original {
  use super::*;
   
  pub fn create_mint(ctx: Context<CreateMint>) -> Result<()> {
    Ok(())
  }

  pub fn create_token_account(ctx: Context<CreateTokenAccount>) -> Result<()> {
    Ok(())
  }
  pub fn mint_tokens(ctx: Context<MintTokens>, amount: u64) -> Result<()> {
  mint_to(
    CpiContext::new(
      ctx.accounts.token_program.to_account_info(),
      MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.token_account.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
    },
    ),
    amount,
  )?;
  Ok(())
}

pub fn transfer_tokens(ctx: Context<TransferTokens>, amount: u64) -> Result<()> {
  transfer(
    CpiContext::new(
      ctx.accounts.token_program.to_account_info(),
      Transfer{
        from: ctx.accounts.from.to_account_info(),
        to: ctx.accounts.to.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
      },
    ),
     amount,
  )?;
  Ok(())
}

pub fn burn_tokens(ctx: Context<BurnTokens>, amount: u64) -> Result<()> {
  burn(
    CpiContext::new(
      ctx.accounts.token_program.to_account_info(),
      Burn{
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.token_account.to_account_info(),
        authority: ctx.accounts.authority.to_account_info(),
      },
    ), 
    amount,
  )?;
  Ok(())
}
}


#[derive(Accounts)]
pub struct CreateMint<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,


    #[account(
      init,
      payer = signer,
      mint::decimals = 6,
      mint::authority = signer.key(),
      mint::freeze_authority = signer.key(),    
)]

    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,

}
//This creates an associated token account
#[derive(Accounts)]

pub struct CreateTokenAccount<'info> {
  #[account(mut)]
  pub signer: Signer<'info>,
  #[account(
    init,
    payer = signer,
    associated_token::mint = mint,
    associated_token::authority = signer,
)]
  pub token_account: Account<'info, TokenAccount>,

  pub mint: Account<'info, Mint>,
  pub token_program: Program<'info, Token>,
  pub system_program: Program<'info, System>,
  pub associated_token_program: Program<'info, AssociatedToken>,
}

#[derive(Accounts)]
pub struct MintTokens<'info> {
    #[account(mut)]
    pub mint: Account<'info, Mint>,
    #[account(mut)]
    pub token_account: Account<'info, TokenAccount>,
    pub authority: Signer<'info>,
    pub token_program: Program<'info, Token>,
} 
#[derive(Accounts)]
pub struct BurnTokens<'info> {
  #[account(mut)]
  pub mint: Account<'info, Mint>,
  #[account(mut)]
  pub token_account: Account<'info, TokenAccount>,
  pub authority: Signer<'info>,
  pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct TransferTokens<'info> {
  #[account(mut)]
  pub from: Account<'info, TokenAccount>,
  #[account(mut)]
  pub to: Account<'info, TokenAccount>,
  pub authority: Signer<'info>,
  pub token_program: Program<'info,Token>,

}