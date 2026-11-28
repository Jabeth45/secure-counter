Secure Counter

A small Solana program, written in Rust with Anchor, where a counter can only be changed by its owner.

I built it to practice the basic security checks every Solana program needs. My goal is to work in smart-contract and blockchain security, so I wanted to start with the checks I would look for when auditing someone else's code.

Links
	
Demo clip	https://drive.google.com/file/d/1EE94jCJMRafxHlF8Bl5nuzw2FAPGUUKN/view?usp=drive_link
Live page	https://jabeth45.github.io/secure-counter/
Explorer (devnet)	https://explorer.solana.com/address/EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ?cluster=devnet
Program ID	EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ
Network	Solana devnet
What it does
Instruction	What it does	Who can call it
initialize	Creates the counter, saves the signer as the owner, sets the count to 0	Anyone (they become the owner)
increment	Adds 1 to the count and logs the new value	Only the owner
reset	Sets the count back to 0	Only the owner
Security checks
Signer check. The authority has to sign the transaction (Signer<'info>), so nobody can act on the owner's behalf.
Ownership check. has_one = authority compares the owner stored in the counter with the signer. If they differ, the call fails with the error Unauthorized.
Overflow protection. The count uses checked_add, so it returns the error Overflow instead of wrapping around.
What was built before vs. during the hackathon

Before the hackathon (26 Nov 2026): the initialize and increment instructions with the signer check, ownership check and overflow protection, deployed to devnet as part of the Solana Rust Bootcamp.

During the hackathon (27-29 Nov 2026): the reset instruction, code comments, this README, the live page and the demo clip.

AI tools (Claude) helped me with parts of the code and the documentation. The demo clip uses a voiceover generated with ElevenLabs. I tested the program myself in Solana Playground.

How to try it
Open https://beta.solpg.io and create a new Anchor project.
Replace src/lib.rs with the file in this repo.
Create a devnet wallet, get devnet SOL from https://faucet.solana.com, then press Build and Deploy.
In the Test panel, run initialize, then increment, then reset.
Try increment from a different wallet. It should fail with "Only the authority can change this counter".
Tech

Rust, Anchor, Solana (devnet), Solana Playground.

What I would add next
Tests that run automatically.
A simple web page that connects a wallet and calls the instructions.
Closing the counter account to get the rent back.
