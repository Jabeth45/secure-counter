# Secure Counter

A small Solana program, written in Rust with Anchor, where a counter can only be changed by its owner.

I built it to practice the basic security checks every Solana program needs. My goal is to work in smart-contract and blockchain security, so I wanted to start with the checks I would look for when auditing someone else's code.

## Live on devnet

- **Program ID:** `EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ`
- **Network:** Solana devnet
- **Explorer:** https://explorer.solana.com/address/EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ?cluster=devnet
- **Live page:** (https://jabeth45.github.io/secure-counter/)
- **Demo video (under 3 min):** [DEMO CLIP]REPLACE_WITH_VIDEO_URL

## What it does

| Instruction | What it does | Who can call it |
|---|---|---|
| `initialize` | Creates the counter, saves the signer as the owner, sets the count to 0 | Anyone (they become the owner) |
| `increment` | Adds 1 to the count and logs the new value | Only the owner |
| `reset` | Sets the count back to 0 | Only the owner |

## Security checks

- **Signer check.** The authority has to sign the transaction (`Signer<'info>`), so nobody can act on the owner's behalf.
- **Ownership check.** `has_one = authority` compares the owner stored in the counter with the signer. If they differ, the call fails with the error `Unauthorized`.
- **Overflow protection.** The count uses `checked_add`, so it returns the error `Overflow` instead of wrapping around.

## What was built before vs. during the hackathon

**Before the hackathon (26 Nov 2026):** the `initialize` and `increment` instructions with the signer check, ownership check and overflow protection, deployed to devnet as part of the Solana Rust Bootcamp.

**During the hackathon (27-29 Nov 2026):** the `reset` instruction, code comments, this README and the live page.

AI tools (Claude) helped me with parts of the code and the documentation. I tested the program myself in Solana Playground.

## How to try it

1. Open https://beta.solpg.io and create a new Anchor project.
2. Replace `src/lib.rs` with the file in this repo.
3. Create a devnet wallet, get devnet SOL from https://faucet.solana.com, then press Build and Deploy.
4. In the Test panel, run `initialize`, then `increment`, then `reset`.
5. Try `increment` from a different wallet. It should fail with "Only the authority can change this counter".

## Tech

Rust, Anchor, Solana (devnet), Solana Playground.

## What I would add next

- Tests that run automatically.
- A simple web page that connects a wallet and calls the instructions.
- Closing the counter account to get the rent back.
