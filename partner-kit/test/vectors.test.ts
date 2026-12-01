import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Keypair } from "@stellar/stellar-sdk";
import { cancelDigest, leverageDigest, orderDigest, toHex } from "../src/signing";
import { signWebhook, verifyWebhook } from "../src/webhooks";

// Vectors produced by the BlockFinaX app and checked against the testnet clearinghouse
// contract's own order_hash and leverage_hash (CDOVPGCR...GLEX).
const v = JSON.parse(readFileSync(new URL("./vectors.json", import.meta.url), "utf8"));
const big = (o: Record<string, unknown>, keys: string[]) => ({ ...o, ...Object.fromEntries(keys.map((k) => [k, BigInt(String(o[k]))])) });

test("order digest matches the contract", () => {
  const order = big(v.order, ["price", "size", "nonce", "expiry"]) as any;
  assert.equal(toHex(orderDigest(v.contract, order)), v.orderDigest);
});

test("the trading key's signature over the order", () => {
  const tk = Keypair.fromRawEd25519Seed(Buffer.alloc(32, v.tradingKeySeedByte));
  assert.equal(Buffer.from(tk.rawPublicKey()).toString("hex"), v.key);
  const order = big(v.order, ["price", "size", "nonce", "expiry"]) as any;
  assert.equal(toHex(tk.sign(Buffer.from(orderDigest(v.contract, order)))), v.orderSignature);
});

test("leverage digest matches the contract", () => {
  assert.equal(toHex(leverageDigest(v.contract, big(v.leverage, ["nonce", "expiry"]) as any)), v.leverageDigest);
});

test("cancel digest matches the server", () => {
  assert.equal(toHex(cancelDigest(v.contract, big(v.cancel, ["expiry"]) as any)), v.cancelDigest);
});

test("webhook signatures: valid, changed body, wrong secret, too old", () => {
  const body = JSON.stringify({ id: "evt_1", type: "perps.fill" });
  const now = 1_800_000_000;
  const sig = signWebhook("whsec_test", body, now);
  assert.equal(verifyWebhook("whsec_test", body, sig, now), true);
  assert.equal(verifyWebhook("whsec_test", body + " ", sig, now), false);
  assert.equal(verifyWebhook("whsec_other", body, sig, now), false);
  assert.equal(verifyWebhook("whsec_test", body, sig, now + 301), false);
});
