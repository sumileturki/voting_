use anchor_lang::prelude::*;

declare_id!("6SgykbW4tRcy3dtd4N7FxPcurNwW2nD8UXi3c7eJ1w3C");

#[program]
pub mod voting {
    use super::*;

    pub fn init_poll(
        ctx: Context<InitPoll>,
        poll_id: u64,
        start: u64,
        end: u64,
        name: String,
        description: String,
    ) -> Result<()> {
        require!(start < end, ErrorCode::InvalidTime);

        let poll = &mut ctx.accounts.poll_account;

        poll.poll_id = poll_id;
        poll.poll_name = name;
        poll.description = description;
        poll.voting_start = start;
        poll.poll_voting_end = end;
        poll.poll_option_index = 0;

        Ok(())
    }

    pub fn init_candidate(
        ctx: Context<InitCandidate>,
        poll_id: u64,
        candidate_name: String,
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate_account;
        let poll = &mut ctx.accounts.poll_account;

        let index = poll.poll_option_index;

        candidate.candidate_name = candidate_name;
        candidate.candidate_votes = 0;
        candidate.poll_id = poll_id;
        candidate.index = index;

        poll.poll_option_index += 1;

        Ok(())
    }

    pub fn vote(
        ctx: Context<Vote>,
        poll_id: u64,
        _candidate_index: u64,
    ) -> Result<()> {
        let poll = &ctx.accounts.poll_account;
        let candidate = &mut ctx.accounts.candidate_account;
        let voter = &mut ctx.accounts.voter_account;

        let clock = Clock::get()?;

        require!(
            clock.unix_timestamp as u64 >= poll.voting_start,
            ErrorCode::VotingNotStarted
        );
        require!(
            clock.unix_timestamp as u64 <= poll.poll_voting_end,
            ErrorCode::VotingEnded
        );

        require!(!voter.has_voted, ErrorCode::AlreadyVoted);

        candidate.candidate_votes += 1;

        voter.has_voted = true;
        voter.voter = ctx.accounts.signer.key();

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct InitPoll<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Pollaccount::INIT_SPACE,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, Pollaccount>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id: u64, candidate_name: String)]
pub struct InitCandidate<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, Pollaccount>,

    #[account(
        init,
        payer = signer,
        space = 8 + CandidateAccount::INIT_SPACE,
        seeds = [
            b"candidate",
            poll_id.to_le_bytes().as_ref(),
            poll_account.poll_option_index.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub candidate_account: Account<'info, CandidateAccount>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id: u64, candidate_index: u64)]
pub struct Vote<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll_account: Account<'info, Pollaccount>,

    #[account(
        mut,
        seeds = [
            b"candidate",
            poll_id.to_le_bytes().as_ref(),
            candidate_index.to_le_bytes().as_ref()
        ],
        bump
    )]
    pub candidate_account: Account<'info, CandidateAccount>,

    #[account(
        init,
        payer = signer,
        space = 8 + VoterAccount::INIT_SPACE,
        seeds = [
            b"voter",
            poll_id.to_le_bytes().as_ref(),
            signer.key().as_ref()
        ],
        bump
    )]
    pub voter_account: Account<'info, VoterAccount>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Pollaccount {
    pub poll_id: u64,

    #[max_len(32)]
    pub poll_name: String,

    #[max_len(230)]
    pub description: String,

    pub voting_start: u64,
    pub poll_voting_end: u64,

    pub poll_option_index: u64,
}

#[account]
#[derive(InitSpace)]
pub struct CandidateAccount {
    pub poll_id: u64,

    #[max_len(32)]
    pub candidate_name: String,

    pub candidate_votes: u64,

    pub index: u64,
}

#[account]
#[derive(InitSpace)]
pub struct VoterAccount {
    pub voter: Pubkey,
    pub has_voted: bool,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid voting time range")]
    InvalidTime,

    #[msg("Voting has not started yet")]
    VotingNotStarted,

    #[msg("Voting has ended")]
    VotingEnded,

    #[msg("You have already voted")]
    AlreadyVoted,
}