# Secure Counter

A Solana on-chain counter built with **Rust and Anchor**, featuring owner-based authorization and overflow protection.

The program allows users to initialize a counter, increment its value, and reset it. State-changing operations are restricted to the counter's recorded authority.

## Overview

**Live application:** https://jabeth45.github.io/secure-counter/

**Network:** Solana Devnet

**Program ID:**
```text
EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ
```

- [View on Solana Explorer](https://explorer.solana.com/address/EeztSJJr74LbY3bKhkjuza9YXuYvCeSMX1GceEQ1L1dJ?cluster=devnet)
- [View source code](https://github.com/Jabeth45/secure-counter)
- Demo video (under 3 min):** [Watch the demo video](https://drive.google.com/file/d/16ss9lFaozYPVvoO7QV6BLk-koE8jbCdZ/view?usp=sharing)

## Features

| Instruction | Description | Authorization |
|---|---|---|
| `initialize` | Creates the counter account, assigns the signer as its owner, and initializes the count to `0`. | Any signer |
| `increment` | Increases the counter by one. | Owner only |
| `reset` | Resets the counter to `0`. | Owner only |

## Security

The program implements several fundamental security checks:

- **Signer validation:** Uses Anchor's `Signer<'info>` constraint to require a valid transaction signature.
- **Ownership validation:** Uses `has_one = authority` to ensure the signer matches the authority stored in the counter account.
- **Overflow protection:** Uses Rust's `checked_add` to prevent integer overflow during increment operations.

Unauthorized state-changing attempts return an `Unauthorized` error.

## How to Run

You can inspect and interact with the program using Solana Playground.

1. Open [Solana Playground](https://beta.solpg.io).
2. Create a new Anchor project.
3. Replace `src/lib.rs` with the source file from this repository.
4. Configure a Devnet wallet and obtain Devnet SOL from the [Solana Faucet](https://faucet.solana.com).
5. Build and deploy the program.
6. Run `initialize`, followed by `increment` and `reset`.
7. Test authorization by attempting to increment from a different wallet.

The unauthorized attempt should fail because the signer does not match the counter's recorded authority.

## Technology Stack

- **Rust** — Program logic
- **Anchor** — Solana program framework
- **Solana** — Blockchain network
- **Solana Playground** — Development and testing

## Future Improvements

- Automated program tests.
- A wallet-connected web interface for interacting with the program.
- Account closure and rent recovery.

## Acknowledgements

AI tools, including Claude, assisted with parts of the code and documentation. The program was tested in Solana Playground.
