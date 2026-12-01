/**
 * BlockFinaX perpetual futures: the messages a trading key signs.
 *
 * These are byte for byte the digests the BlockFinaX perp clearinghouse contract checks
 * (order_digest, leverage_digest) and the cancel request the BlockFinaX server checks. The
 * BlockFinaX app and server use this same code. See test/vectors.test.ts for fixed vectors.
 *
 * Units: prices at 1e6, sizes at 1e7, USDC at 1e7 (stroops). One unit of size gains one USDC
 * when the price rises by one, so notional (USDC) = |size| x price.
 */
import { Address, hash } from "@stellar/stellar-sdk";

export const PRICE_SCALE = 1_000_000;
export const SIZE_SCALE = 10_000_000;
export const USDC_SCALE = 10_000_000;
export const ORDER_TAG = "BFX_PERP_ORDER_V1";
export const LEVERAGE_TAG = "BFX_PERP_LEVERAGE_V1";

export interface PerpOrder {
  account: string;
  /** Raw Ed25519 public key of the trading key, hex. */
  key: string;
  market: number;
  isBuy: boolean;
  /** Limit price at 1e6. */
  price: bigint;
  /** Size in units at 1e7. */
  size: bigint;
  nonce: bigint;
  expiry: bigint;
  reduceOnly: boolean;
}

const be = (value: bigint, bytes: number): Uint8Array => {
  const hex = BigInt.asUintN(bytes * 8, value).toString(16).padStart(bytes * 2, "0");
  const out = new Uint8Array(bytes);
  for (let i = 0; i < bytes; i++) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return out;
};
const hexBytes = (h: string) => {
  const out = new Uint8Array(h.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = parseInt(h.slice(i * 2, i * 2 + 2), 16);
  return out;
};
export const toHex = (b: Uint8Array) => Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");

/** The 32 bytes a trading key signs: the same layout as the contract's `order_digest`. */
export function orderDigest(contractId: string, o: PerpOrder): Uint8Array {
  const parts: Uint8Array[] = [
    new TextEncoder().encode(ORDER_TAG),
    new Uint8Array(Address.fromString(contractId).toScVal().toXDR()),
    new Uint8Array(Address.fromString(o.account).toScVal().toXDR()),
    hexBytes(o.key),
    be(BigInt(o.market), 4),
    new Uint8Array([o.isBuy ? 1 : 0]),
    be(o.price, 16),
    be(o.size, 16),
    be(o.nonce, 8),
    be(o.expiry, 8),
    new Uint8Array([o.reduceOnly ? 1 : 0]),
  ];
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) { all.set(p, at); at += p.length; }
  return new Uint8Array(hash(all as any));
}

/** A trader's leverage choice for one market, signed by their trading key (see the contract). */
export interface LeverageChange { account: string; key: string; market: number; leverage: number; nonce: bigint; expiry: bigint }
export interface LeverageChangeJson { account: string; key: string; market: number; leverage: number; nonce: string; expiry: string }
export const leverageToJson = (c: LeverageChange): LeverageChangeJson => ({ ...c, nonce: String(c.nonce), expiry: String(c.expiry) });
export const leverageFromJson = (j: any): LeverageChange => ({
  account: String(j?.account ?? ""), key: String(j?.key ?? "").toLowerCase(), market: Number(j?.market), leverage: Number(j?.leverage),
  nonce: BigInt(String(j?.nonce ?? "0")), expiry: BigInt(String(j?.expiry ?? "0")),
});

/** The 32 bytes a trading key signs to change leverage (the contract's leverage_digest). */
export function leverageDigest(contractId: string, c: LeverageChange): Uint8Array {
  const parts: Uint8Array[] = [
    new TextEncoder().encode(LEVERAGE_TAG),
    new Uint8Array(Address.fromString(contractId).toScVal().toXDR()),
    new Uint8Array(Address.fromString(c.account).toScVal().toXDR()),
    hexBytes(c.key),
    be(BigInt(c.market), 4),
    be(BigInt(c.leverage), 4),
    be(c.nonce, 8),
    be(c.expiry, 8),
  ];
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) { all.set(p, at); at += p.length; }
  return new Uint8Array(hash(all as any));
}

export interface PerpOrderJson { account: string; key: string; market: number; isBuy: boolean; price: string; size: string; nonce: string; expiry: string; reduceOnly: boolean }
export const orderToJson = (o: PerpOrder): PerpOrderJson => ({ ...o, price: String(o.price), size: String(o.size), nonce: String(o.nonce), expiry: String(o.expiry) });
export const orderFromJson = (o: PerpOrderJson): PerpOrder => ({
  account: String(o.account), key: String(o.key).toLowerCase(), market: Number(o.market), isBuy: Boolean(o.isBuy),
  price: BigInt(o.price), size: BigInt(o.size), nonce: BigInt(o.nonce), expiry: BigInt(o.expiry), reduceOnly: Boolean(o.reduceOnly),
});

export type TimeInForce = "gtc" | "ioc" | "alo";

export const priceToNumber = (p: bigint | string) => Number(p) / PRICE_SCALE;
export const sizeToNumber = (s: bigint | string) => Number(s) / SIZE_SCALE;
export const usdcToNumber = (u: bigint | string) => Number(u) / USDC_SCALE;
export const priceFromNumber = (n: number) => BigInt(Math.round(n * PRICE_SCALE));
export const sizeFromNumber = (n: number) => BigInt(Math.round(n * SIZE_SCALE));

export const CANCEL_TAG = "BFX_PERP_CANCEL_V1";

/**
 * A request to cancel resting orders, signed by the trader's trading key. Used where there is no
 * BlockFinaX session (partner widgets): only the key holder can cancel. Checked by the server only;
 * cancelling never touches the contract. `target` is an order hash, or "all".
 */
export interface CancelRequest { account: string; key: string; target: string; market: number; expiry: bigint }
export function cancelDigest(contractId: string, c: CancelRequest): Uint8Array {
  const parts: Uint8Array[] = [
    new TextEncoder().encode(CANCEL_TAG),
    new Uint8Array(Address.fromString(contractId).toScVal().toXDR()),
    new Uint8Array(Address.fromString(c.account).toScVal().toXDR()),
    hexBytes(c.key),
    new TextEncoder().encode(c.target),
    be(BigInt(c.market), 4),
    be(c.expiry, 8),
  ];
  const all = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) { all.set(p, at); at += p.length; }
  return new Uint8Array(hash(all as any));
}
