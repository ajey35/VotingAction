#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("Hqsa1viS9gw58y5PMVVJGkkB4RvmdPjJEpnjz6oXn49K");

#[program]
pub mod counter {
    use super::*;
    pub fn init_poll(
        ctx: Context<InitPollInst>,
        poll_id: u64,
        desc: String,
        start_at: u64,
        end_at: u64,
    ) -> Result<()> {
        let poll = &mut ctx.accounts.poll;
        poll.poll_id = poll_id;
        poll.desc = desc;
        poll.start_at= start_at;
        poll.end_at = end_at;
        poll.cadidate_count = 0;
        msg!("Poll Initilized With \n poll_id :{} \n poll_desc : {} \n poll_start_at : {} \n poll_end_at : {} \n cadidate_count : {}",poll.poll_id,poll.desc,poll.start_at,poll.end_at,poll.cadidate_count);
        Ok(())
    }
    pub fn init_candidate(
        ctx: Context<InitCandidate>,
        _poll_id: u64,
        candidate_name: String,
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        let poll = &mut ctx.accounts.poll;
        candidate.candidate_name = candidate_name;
        candidate.candidate_votes = 0;
        poll.cadidate_count += 1;
        msg!(
            "Initilized Candidate  {}  and Votes {}",
            candidate.candidate_name,
            candidate.candidate_votes
        );
        Ok(())
    }
    pub fn vote(
        ctx: Context<VoteInstruction>,
        _poll_id: u64,
        _candidate_name: String,
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        candidate.candidate_votes += 1;
        msg!(
            "Candidate {} is Voted and Its Votes {}",
            candidate.candidate_name,
            candidate.candidate_votes
        );
        Ok(())
    }
}
//Defnation of Accounts used in the Program!

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    #[max_len(32)]
    pub candidate_name: String,
    pub candidate_votes: u64,
}

#[account]
#[derive(InitSpace)]
pub struct PollAccount {
    pub poll_id: u64,
    #[max_len(280)]
    pub desc: String,
    pub start_at: u64,
    pub end_at: u64,
    pub cadidate_count: u64,
}

//Defnation of All Instructions used in the Program!
#[derive(Accounts)]
#[instruction(poll_id:u64)]
pub struct InitPollInst<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer=user,
        seeds=[poll_id.to_le_bytes().as_ref()],
        space=8+PollAccount::INIT_SPACE,
        bump

    )]
    pub poll: Account<'info, PollAccount>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
#[instruction(poll_id:u64,candidate_name:String)]
pub struct InitCandidate<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds=[poll_id.to_le_bytes().as_ref()],
        bump

    )]
    pub poll: Account<'info, PollAccount>,
    #[account(
        init,
        payer=user,
        space=8+Candidate::INIT_SPACE,
        seeds=[poll_id.to_le_bytes().as_ref(),candidate_name.as_ref()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id:u64,candidate_name:String)]
pub struct VoteInstruction<'info> {
    pub user: Signer<'info>,
    #[account(
        seeds=[poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, PollAccount>,
    #[account(
        mut,
        seeds=[poll_id.to_le_bytes().as_ref(),candidate_name.as_ref()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,
}
