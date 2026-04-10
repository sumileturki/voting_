import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Voting } from "../target/types/voting";
import { expect } from "chai";
import { PublicKey } from "@solana/web3.js";

describe("voting", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const program = anchor.workspace.Voting as Program<Voting>;

  const pollId = new anchor.BN(1);

  const [pollAddress] = PublicKey.findProgramAddressSync(
    [Buffer.from("poll"), pollId.toArrayLike(Buffer, "le", 8)],
    program.programId
  );

  it("Initializes a poll", async () => {
    await program.methods
      .initPoll(
        pollId,
        new anchor.BN(0), // Start now
        new anchor.BN(Math.floor(Date.now() / 1000) + 10000), // End later
        "Test Poll",
        "Description for test poll"
      )
      .rpc();

    const pollAccount = await program.account.pollaccount.fetch(pollAddress);
    expect(pollAccount.pollId.toNumber()).to.equal(1);
    expect(pollAccount.pollName).to.equal("Test Poll");
  });

  it("Initializes a candidate", async () => {
    const [candidateAddress] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("candidate"),
        pollId.toArrayLike(Buffer, "le", 8),
        new anchor.BN(0).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    await program.methods.initCandidate(pollId, "Candidate 1").rpc();

    const candidateAccount = await program.account.candidateAccount.fetch(
      candidateAddress
    );
    expect(candidateAccount.candidateName).to.equal("Candidate 1");
    expect(candidateAccount.candidateVotes.toNumber()).to.equal(0);
  });

  it("Votes for a candidate", async () => {
    const [candidateAddress] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("candidate"),
        pollId.toArrayLike(Buffer, "le", 8),
        new anchor.BN(0).toArrayLike(Buffer, "le", 8),
      ],
      program.programId
    );

    const [voterAddress] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("voter"),
        pollId.toArrayLike(Buffer, "le", 8),
        program.provider.publicKey!.toBuffer(),
      ],
      program.programId
    );

    await program.methods.vote(pollId, new anchor.BN(0)).rpc();

    const candidateAccount = await program.account.candidateAccount.fetch(
      candidateAddress
    );
    expect(candidateAccount.candidateVotes.toNumber()).to.equal(1);

    const voterAccount = await program.account.voterAccount.fetch(voterAddress);
    expect(voterAccount.hasVoted).to.be.true;
    expect(voterAccount.voter.toString()).to.equal(
      program.provider.publicKey!.toString()
    );
  });
});
