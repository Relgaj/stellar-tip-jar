# Tip Jar — a Soroban smart contract on Stellar

A simple tip jar smart contract built with **Soroban** (Stellar's smart
contract platform) in **Rust**. People send tips in a token (e.g. XLM);
the contract moves the money to the owner and keeps a public,
tamper-proof record of the total and of each tipper.

Built as a beginner-friendly tutorial project.

## What it does
- `tip(from, amount)` — the sender tips the owner. Requires the sender's
  signature, moves the token, and records the amounts.
- `total()` — total tips collected.
- `tips_by(who)` — how much a given address has tipped.
- `owner()` — the jar's owner.

## Tech
- Rust + `soroban-sdk` 30
- Stellar CLI, deployed to Testnet

## Build & test
```
stellar contract build
cargo test
```

## Deploy to Testnet
See the full step-by-step in the video tutorial.

## 🎥 Video tutorial
Coming soon.
