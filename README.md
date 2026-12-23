# Tip Jar and Feature Jar

Two small Soroban contracts on Stellar for paying independent developers.

- **Tip Jar** is for work that's already done. Tips go straight to the owner.
- **Feature Jar** is for work that isn't done yet. Backers fund a feature, the
  contract holds the money, and the developer is paid only after backers approve
  the result.

**Live demo (testnet):** [Tip Jar](https://relgaj.github.io/stellar-tip-jar/) ·
[Feature Jar](https://relgaj.github.io/stellar-tip-jar/feature.html)

## How Feature Jar works

1. **Fund.** A developer opens a jar with a title, a price and time limits.
   Backers pledge XLM until the goal is reached.
2. **Build.** The developer does the work and submits a link to it.
3. **Review.** Backers approve the work. Votes are weighted by pledge.
4. **Pay.** When more than half of the money has approved, the contract pays the
   developer in the same transaction.

If a deadline passes before payment, every backer can take their pledge back.
That covers all three cases: goal missed, nothing delivered, work not approved.

## Contracts

| | Source | Testnet contract |
|---|---|---|
| Tip Jar | `src/` | [`CBA4…XYR5`](https://stellar.expert/explorer/testnet/contract/CBA4ZNOHB3IM3OEOXV6Q4DBM5NZYFI7NDJCNL76YDGJGS24GRCGRXYR5) |
| Feature Jar | `feature-jar/src/` | [`CBZP…JYI4`](https://stellar.expert/explorer/testnet/contract/CBZPU2W6UBTQK2UXNNHJAUW5KGRWJNCRZRGCXHCGFRG45WIEA3H7JYI4) |

**Tip Jar:** `tip`, `total`, `tips_by`, `owner`

**Feature Jar:** `create`, `pledge`, `deliver`, `approve`, `refund`, `jar`, `count`, `pledge_of`

## Build and test

```
cargo test
stellar contract build

cd feature-jar
cargo test
stellar contract build
```

## Deploy Feature Jar

The only argument is the token to use, here native XLM on testnet:

```
stellar contract deploy --wasm target/wasm32v1-none/release/feature_jar.wasm --source-account alice --network testnet -- --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
```

## Known limits

- A developer can't pledge to their own jar, but could use a second wallet. If that
  wallet puts in more than half of the money, it can approve the work alone.
- Backers who like the work but never approve it leave the developer unpaid.
  A possible next step is a dispute window, where silence counts as approval.
- The contracts haven't been audited. Testnet only.
