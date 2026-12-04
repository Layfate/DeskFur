//! DeskFur Pro license keys, checked offline.
//!
//! A key is `DF1-` followed by Crockford base32 groups of 5. It decodes to an 11-byte payload
//! (version 1, the issue day as days since 2026-01-01, and 8 bytes identifying the buyer) and an
//! Ed25519 signature over `"DeskFur-Pro-v1" || payload`. Only the website server holds the
//! private key (`tools/license/` issues keys the same way); the app only has [`PUBLIC_KEY`], so
//! checking a key needs no network.

/// The public half of the DeskFur signing key (`node tools/license/keygen.mjs` prints both).
pub const PUBLIC_KEY: [u8; 32] = [
    0xa1, 0xed, 0x35, 0xaa, 0x2a, 0xb6, 0x28, 0x17, 0x88, 0x2e, 0xd7, 0x1c, 0x13, 0xa8, 0xcc, 0x57, 0x5f, 0xa6, 0x41, 0xc4,
    0xcb, 0xc7, 0x24, 0xda, 0x0e, 0xf3, 0x5e, 0xe8, 0xab, 0xa2, 0x81, 0x8b,
];

const DOMAIN: &[u8] = b"DeskFur-Pro-v1";
const PAYLOAD_LEN: usize = 11;
const TOKEN_LEN: usize = PAYLOAD_LEN + 64;
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// A valid Pro license.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct License {
    /// Days since 2026-01-01 when the key was issued.
    pub issued_day: u16,
    /// First 8 bytes of SHA-256 of the buyer's email or order id.
    pub buyer: [u8; 8],
}

fn decode_base32(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 5 / 8);
    let (mut value, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let c = match c.to_ascii_uppercase() {
            b'O' => b'0',
            b'I' | b'L' => b'1',
            c => c,
        };
        let v = ALPHABET.iter().position(|&a| a == c)? as u32;
        value = (value << 5) | v;
        bits += 5;
        if bits >= 8 {
            out.push((value >> (bits - 8)) as u8);
            bits -= 8;
            value &= (1 << bits) - 1;
        }
    }
    Some(out)
}

/// Checks `key` against `public_key`.
pub fn verify_with(public_key: &[u8; 32], key: &str) -> Option<License> {
    let key = key.trim();
    let rest = key.strip_prefix("DF1-").or_else(|| key.strip_prefix("df1-"))?;
    let body: String = rest.chars().filter(|c| !matches!(c, '-' | ' ' | '\n' | '\r' | '\t')).collect();
    if body.len() > 140 {
        return None;
    }
    let bytes = decode_base32(&body)?;
    if bytes.len() < TOKEN_LEN {
        return None;
    }
    let (payload, sig) = bytes[..TOKEN_LEN].split_at(PAYLOAD_LEN);
    if payload[0] != 1 {
        return None;
    }
    let pk = ed25519_compact::PublicKey::from_slice(public_key).ok()?;
    let sig = ed25519_compact::Signature::from_slice(sig).ok()?;
    let mut msg = Vec::with_capacity(DOMAIN.len() + PAYLOAD_LEN);
    msg.extend_from_slice(DOMAIN);
    msg.extend_from_slice(payload);
    pk.verify(&msg, &sig).ok()?;
    let mut buyer = [0u8; 8];
    buyer.copy_from_slice(&payload[3..11]);
    Some(License { issued_day: u16::from_le_bytes([payload[1], payload[2]]), buyer })
}

/// Checks a DeskFur Pro key. `None` for anything that is not a genuine key.
pub fn verify(key: &str) -> Option<License> {
    verify_with(&PUBLIC_KEY, key)
}

/// Finds a key inside pasted text (an email, a web page) and checks it.
pub fn find_in(text: &str) -> Option<(String, License)> {
    let start = text.find("DF1-").or_else(|| text.find("df1-"))?;
    let tail: String = text[start..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
    verify(&tail).map(|l| (tail, l))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Issued by tools/license/license.mjs with a throwaway key pair.
    const TEST_PUB: [u8; 32] = [
        6, 23, 47, 33, 207, 74, 205, 65, 5, 55, 215, 91, 12, 184, 63, 146, 60, 7, 241, 215, 192, 238, 231, 97, 240, 168, 195,
        132, 155, 253, 127, 176,
    ];
    const TEST_KEY: &str = "DF1-058G3-5SXZS-33XJ2-QGQRX-XP02D-W9PQY-A4KXM-AMPZB-F425R-P4T4R-MHR4J-KJV75-VH87E-J1ECE-YP1N2-QHVDW-F5N7X-YCETH-S5Y90-M950B-6XY2Q-5NH8K-W0HPE-527G2";

    #[test]
    fn a_key_from_the_node_issuer_verifies() {
        let l = verify_with(&TEST_PUB, TEST_KEY).expect("valid");
        // 2026-12-04 is day 337 of 2026.
        assert_eq!(l.issued_day, 337);
        // Lower case, spaces and line breaks are fine.
        let messy = format!("df1-{}", TEST_KEY[4..].to_lowercase().replace('-', " \n "));
        assert!(verify_with(&TEST_PUB, &messy).is_some());
    }

    #[test]
    fn tampered_or_foreign_keys_fail() {
        // Same key, real public key: signed by someone else.
        assert!(verify(TEST_KEY).is_none());
        let mut bad = TEST_KEY.to_string();
        bad.replace_range(5..6, if &bad[5..6] == "5" { "6" } else { "5" });
        assert!(verify_with(&TEST_PUB, &bad).is_none());
        assert!(verify_with(&TEST_PUB, "DF1-").is_none());
        assert!(verify_with(&TEST_PUB, "hello").is_none());
        assert!(verify_with(&TEST_PUB, &"DF1-ZZZZZ".repeat(40)).is_none());
    }

    #[test]
    fn finds_a_key_in_pasted_text() {
        assert!(find_in("Thanks! Your key: DF1-ABC").is_none());
        assert!(find_in("nothing here").is_none());
    }
}
