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

## How to run

**Fastest way, nothing to build:** open the [live demo](https://relgaj.github.io/stellar-tip-jar/).

1. Install the [Varial](https://varialwallet.com/) wallet (formerly Freighter) and switch it to Test Net.
2. Press **Connect Varial wallet**, then **Get free test XLM**.
3. On Tip Jar, send a tip. On Feature Jar, open a jar or pledge to one.

**Run the pages locally:**

```
git clone https://github.com/Relgaj/stellar-tip-jar
cd stellar-tip-jar
python -m http.server 8000
```

Then open http://localhost:8000. The pages use the testnet contracts listed
above. There are no environment variables and no keys to set.

**Build and test the contracts** (needs Rust with the `wasm32v1-none` target and
the Stellar CLI):

```
cargo test
stellar contract build

cd feature-jar
cargo test
stellar contract build
```

## Deploy Feature Jar

Create a funded testnet account first:

```
stellar keys generate alice --network testnet --fund
```

The only argument is the token to use, here native XLM on testnet:

```
stellar contract deploy --wasm target/wasm32v1-none/release/feature_jar.wasm --source-account alice --network testnet -- --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
```

## Status

- Testnet only, not audited.
- Both contracts and both pages work end to end. Nothing is mocked.
