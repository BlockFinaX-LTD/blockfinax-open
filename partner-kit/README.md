# BlockFinaX partner kit

Everything a partner needs to put BlockFinaX trading inside their own product.

| File | What it is |
|---|---|
| `widget/widget.js` | The loader your page includes. `BlockFinaX.mount({ element, key, account, signTransaction })` puts the trading screen in a frame and passes signing requests to your wallet. Served at `https://testnet.blockfinax.com/widget.js`. |
| `src/signing.ts` | The messages a trading key signs: `orderDigest`, `leverageDigest` and `cancelDigest`, byte for byte what the BlockFinaX contract and server check. |
| `src/webhooks.ts` | `verifyWebhook(secret, rawBody, header)`: check that a `perps.fill` event came from BlockFinaX. |
| `test/` | Fixed vectors produced by BlockFinaX and checked against the testnet contract's own `order_hash` and `leverage_hash`. |

The widget signs orders for you; `src/signing.ts` is for partners who want to check what is signed, or build their own screens.

Guide: [Embed the trading widget](https://docs.blockfinax.com/stellar/developers/guides/embed-the-widget).
