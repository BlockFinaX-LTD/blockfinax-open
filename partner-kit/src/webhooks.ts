/**
 * BlockFinaX partner webhooks: checking that an event really came from BlockFinaX.
 *
 * Each request carries `BFX-Signature: t=<unix seconds>,v1=<hex>`, where v1 is the HMAC-SHA256
 * of `${t}.${rawBody}` with your webhook signing secret (Partner dashboard > Webhooks).
 * Check it against the raw request body, before parsing it.
 */
import { createHmac, timingSafeEqual } from "node:crypto";

export function verifyWebhook(secret: string, rawBody: string, header: string, now = Math.floor(Date.now() / 1000), toleranceSeconds = 300): boolean {
  const parts = Object.fromEntries(header.split(",").map((p) => p.split("=") as [string, string]));
  const t = Number(parts.t);
  if (!Number.isFinite(t) || Math.abs(now - t) > toleranceSeconds || !/^[0-9a-f]{64}$/.test(parts.v1 ?? "")) return false;
  const expected = createHmac("sha256", secret).update(`${t}.${rawBody}`).digest();
  return timingSafeEqual(expected, Buffer.from(parts.v1, "hex"));
}

/** How BlockFinaX signs (for your own tests). */
export function signWebhook(secret: string, rawBody: string, t = Math.floor(Date.now() / 1000)): string {
  return `t=${t},v1=${createHmac("sha256", secret).update(`${t}.${rawBody}`).digest("hex")}`;
}

/** The fill event sent when one of your users' orders fills. */
export interface PerpsFillEvent {
  id: string;
  type: "perps.fill";
  created: string;
  data: {
    fillId: number; market: number; pair: string | null; orderHash: string; account: string;
    role: "taker" | "maker"; side: "buy" | "sell"; price: number; size: number; notional: number;
    partnerFeeBps: number; partnerFee: number; settlement: string;
  };
}
