# BlockFinaX open components

BlockFinaX is a marketplace for currency risk in African markets, built on Stellar: businesses buy cover against moves in USD/NGN, USD/GHS and other pairs, traders use USDC perpetual futures on those currencies, and partners offer both inside their own products.

This repository holds the parts of BlockFinaX that are meant to be open. We intend to make the rest of the source code public; **for now the core platform (pricing, the market-rate service, the perps engine and the back office) is private.** If you are a reviewer, a bounty participant or a partner, you can ask for read access at hello@blockfinax.com.

- Website: https://blockfinax.com
- Testnet app: https://testnet.blockfinax.com
- Docs: https://docs.blockfinax.com

## What is here

| Folder | What it is | Status |
|---|---|---|
| [`partner-kit/`](partner-kit) | For partners embedding BlockFinaX trading: the widget loader, the exact messages a trading key signs (orders, leverage, cancels), and webhook verification. Tested against fixed vectors that match the deployed contract. | Live on Stellar testnet |
| [`examples/partner-site/`](examples/partner-site) | A one-page partner website with a throwaway testnet wallet that mounts the widget and signs what it asks. | Testnet |
| [`contracts/transfer-allowlist-policy/`](contracts/transfer-allowlist-policy) | An OpenZeppelin smart-account policy for Soroban: a token rule may only `transfer` from the account to listed recipients. No admin, not upgradable. | Deployed on testnet |

## Verifying the deployed contract

The transfer allow-list policy is deployed on Stellar testnet at
[`CA5BPWHNBVIPNQ5J66UBZDSW2J4VITR7OJLU6IVHOHR6ESE2JM2H4WKQ`](https://stellar.expert/explorer/testnet/contract/CA5BPWHNBVIPNQ5J66UBZDSW2J4VITR7OJLU6IVHOHR6ESE2JM2H4WKQ).
Building this folder gives the same code hash as the deployed contract:

```bash
cd contracts/transfer-allowlist-policy
cargo test
stellar contract build
shasum -a 256 target/wasm32v1-none/release/blockfinax_transfer_allowlist_policy.wasm
# a0dae506129f12276e0922c04b9e7b0786f173e61d2b72aa7907e3fa1f66850c
```

## Partner kit

```bash
cd partner-kit
npm install
npm test
```

How to embed the widget, sign transactions with your users' wallets, read fills and verify webhooks: [Embed the trading widget](https://docs.blockfinax.com/stellar/developers/guides/embed-the-widget).

## What comes next

- A TypeScript SDK for partners who build their own trading screens.
- The protocol contracts (currency pool, oracles, perps clearinghouse), published and verified against their deployed code after the mainnet audit.

## Licence

Apache 2.0. See [LICENSE](LICENSE).

## Security

Please report security issues privately. See [SECURITY.md](SECURITY.md).
