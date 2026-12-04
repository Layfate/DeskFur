// Makes a new DeskFur signing key pair.
//   node tools/license/keygen.mjs
// Prints DESKFUR_SIGNING_KEY (keep it secret: website server env only) and the Rust constant
// for crates/core/src/license.rs. A new key pair invalidates every key issued with the old one.
import crypto from "node:crypto";
import { rawPublicKey } from "./license.mjs";

const { privateKey } = crypto.generateKeyPairSync("ed25519");
const secret = privateKey.export({ format: "der", type: "pkcs8" }).toString("base64");
const pub = [...rawPublicKey(privateKey)].map((b) => "0x" + b.toString(16).padStart(2, "0"));
console.log("DESKFUR_SIGNING_KEY=" + secret);
console.log("\npub const PUBLIC_KEY: [u8; 32] = [" + pub.join(", ") + "];");
