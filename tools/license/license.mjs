// DeskFur Pro license keys: Ed25519-signed, verified offline by the app (crates/core/src/license.rs).
//
// token   = payload (11 bytes) || signature (64 bytes), Crockford base32, "DF1-" + groups of 5
// payload = [1 (version), issued day (u16 LE, days since 2026-01-01), id (8 bytes)]
// signed  = "DeskFur-Pro-v1" || payload
//
// The id is the first 8 bytes of SHA-256(lowercased email or order id), so a key identifies
// its buyer without containing their email.
import crypto from "node:crypto";

const ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const DOMAIN = Buffer.from("DeskFur-Pro-v1");
const EPOCH = Date.UTC(2026, 0, 1);

export function base32(bytes) {
  let out = "", bits = 0, value = 0;
  for (const b of bytes) {
    value = (value << 8) | b;
    bits += 8;
    while (bits >= 5) {
      out += ALPHABET[(value >>> (bits - 5)) & 31];
      bits -= 5;
    }
  }
  if (bits > 0) out += ALPHABET[(value << (5 - bits)) & 31];
  return out;
}

export function payload(buyer, issued = new Date()) {
  const day = Math.max(0, Math.floor((issued.getTime() - EPOCH) / 86400000)) & 0xffff;
  const id = crypto.createHash("sha256").update(String(buyer).trim().toLowerCase()).digest().subarray(0, 8);
  const p = Buffer.alloc(11);
  p[0] = 1;
  p.writeUInt16LE(day, 1);
  id.copy(p, 3);
  return p;
}

/** privateKey: a Node KeyObject, PEM text, or the base64 of a PKCS#8 DER key. */
export function loadPrivateKey(key) {
  if (typeof key !== "string") return key;
  if (key.includes("BEGIN")) return crypto.createPrivateKey(key);
  return crypto.createPrivateKey({ key: Buffer.from(key, "base64"), format: "der", type: "pkcs8" });
}

export function issue(privateKey, buyer, issued = new Date()) {
  const p = payload(buyer, issued);
  const sig = crypto.sign(null, Buffer.concat([DOMAIN, p]), loadPrivateKey(privateKey));
  const body = base32(Buffer.concat([p, sig]));
  return "DF1-" + body.match(/.{1,5}/g).join("-");
}

/** The raw 32-byte public key, for the PUBLIC_KEY constant in license.rs. */
export function rawPublicKey(privateKey) {
  const der = crypto.createPublicKey(loadPrivateKey(privateKey)).export({ format: "der", type: "spki" });
  return der.subarray(der.length - 32);
}
