use anchor_lang::prelude::*;
declare_id!("CWMnw5FU5d5fyjRQHxkh3Bjj57oRxN8j3w3eZJDCgd5e");
#[program]
pub mod cal {
    use super::*;
    pub fn init(ctx:Context<Initialize>,int_value:u32)->Result<()>{
        ctx.accounts.account.num=int_value;
        Ok(())
    }
    pub fn replicate(ctx:Context<Double>)->Result<()>{
        ctx.accounts.account.num=ctx.accounts.account.num*2;
        Ok(())
    }
    pub fn accumulate(ctx:Context<Add>,num:u32)->Result<()>{
        ctx.accounts.account.num=ctx.accounts.account.num+num;
        Ok(())
    }
}
#[account]
pub struct Datashape{
    pub num:u32
}

#[derive(Accounts)]
pub struct Initialize<'info>{
    #[account(init,payer=signer,space=8+4)]
    pub account:Account<'info,Datashape>, 
    #[account(mut)]
    pub signer:Signer<'info>,
     pub system_program: Program<'info,System>,
}

#[derive(Accounts)]
pub struct Double<'info>{
     #[account(mut)]
    pub account:Account<'info,Datashape>,
    
    pub signer:Signer<'info>,
}

#[derive(Accounts)]
pub struct Add<'info>{
     #[account(mut)]
    pub account:Account<'info,Datashape>, 
    
    pub signer:Signer<'info>,
}

