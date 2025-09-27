//-------------------------------------------------------------------------------
///
/// TASK: Implement the remove comment functionality for the Twitter program
/// 
/// Requirements:
/// - Close the comment account and return rent to comment author
/// - Validate that only the comment author can remove their own comment
/// - Ensure the comment account exists and is properly initialized
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;

use crate::states::*;

pub fn remove_comment(_ctx: Context<RemoveCommentContext>) -> Result<()> {
    // All validation is handled by account constraints
    // The account will be automatically closed and rent returned
    Ok(())
}

#[derive(Accounts)]
pub struct RemoveCommentContext<'info> {
    #[account(mut)]
    pub comment_author: Signer<'info>,
    #[account(
        mut,
        close = comment_author,
        has_one = comment_author,
        seeds = [
            COMMENT_SEED.as_bytes(),
            comment_author.key().as_ref(),
            {&anchor_lang::solana_program::hash::hash(comment.content.as_bytes()).to_bytes()},
            comment.parent_tweet.as_ref()
        ],
        bump = comment.bump
    )]
    pub comment: Account<'info, Comment>,
}