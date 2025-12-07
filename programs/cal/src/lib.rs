use anchor_lang::prelude::*;

declare_id!("CWMnw5FU5d5fyjRQHxkh3Bjj57oRxN8j3w3eZJDCgd5e");

#[program]
pub mod cal {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
