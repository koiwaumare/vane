//! Pure-Rust Vane Vault cryptography & data model.
//! Implements RFC 4648 Base32 decoding, pure-Rust SHA-1 / HMAC-SHA1,
//! RFC 6238 TOTP 2FA codes (compatible with Google Authenticator, Authy,
//! Microsoft Authenticator), and `otpauth://` URI parsing — zero external crates.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TotpEntry {
    pub id: u64,
    pub issuer: String,
    pub account: String,
    pub secret_b32: String,
    #[serde(default = "default_digits")]
    pub digits: u32,
    #[serde(default = "default_period")]
    pub period: u64,
}

fn default_digits() -> u32 {
    6
}

fn default_period() -> u64 {
    30
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: u64,
    pub site: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WalletKind {
    #[default]
    Card,
    Crypto,
    Bank,
}

impl WalletKind {
    pub fn label(self) -> &'static str {
        match self {
            WalletKind::Card => "Payment Card",
            WalletKind::Crypto => "Crypto Address",
            WalletKind::Bank => "Bank / IBAN",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalletEntry {
    pub id: u64,
    pub kind: WalletKind,
    pub label: String,
    /// Card holder name or network (e.g. "Ethereum Mainnet").
    #[serde(default)]
    pub subtitle: String,
    /// Card number, crypto public address, or account/IBAN.
    pub value: String,
    /// Optional expiry (MM/YY) for cards.
    #[serde(default)]
    pub expiry: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultData {
    #[serde(default = "default_next_id")]
    pub next_id: u64,
    #[serde(default)]
    pub totp: Vec<TotpEntry>,
    #[serde(default)]
    pub passwords: Vec<PasswordEntry>,
    #[serde(default)]
    pub wallet: Vec<WalletEntry>,
}

fn default_next_id() -> u64 {
    1
}

impl Default for VaultData {
    fn default() -> Self {
        Self {
            next_id: 1,
            totp: Vec::new(),
            passwords: Vec::new(),
            wallet: Vec::new(),
        }
    }
}

impl VaultData {
    pub fn alloc_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }
}

/// Decodes RFC 4648 Base32 (case-insensitive, ignores spaces, hyphens, and `=`).
pub fn decode_base32(input: &str) -> Option<Vec<u8>> {
    let mut buffer: u32 = 0;
    let mut bits_left: i32 = 0;
    let mut out = Vec::with_capacity(input.len() * 5 / 8 + 1);
    for b in input.bytes() {
        if b == b' ' || b == b'-' || b == b'\t' || b == b'\n' || b == b'\r' || b == b'=' {
            continue;
        }
        let val = match b.to_ascii_uppercase() {
            b'A'..=b'Z' => (b.to_ascii_uppercase() - b'A') as u32,
            b'2'..=b'7' => (b - b'2' + 26) as u32,
            _ => return None,
        };
        buffer = (buffer << 5) | val;
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            out.push(((buffer >> bits_left) & 0xFF) as u8);
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Pure-Rust SHA-1 digest (FIPS 180-4) used exclusively for RFC 6238 HMAC-SHA1 TOTP.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x6745_2301;
    let mut h1: u32 = 0xEFCD_AB89;
    let mut h2: u32 = 0x98BA_DCFE;
    let mut h3: u32 = 0x1032_5476;
    let mut h4: u32 = 0xC3D2_E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDCu32),
                _ => (b ^ c ^ d, 0xCA62_C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    out[0..4].copy_from_slice(&h0.to_be_bytes());
    out[4..8].copy_from_slice(&h1.to_be_bytes());
    out[8..12].copy_from_slice(&h2.to_be_bytes());
    out[12..16].copy_from_slice(&h3.to_be_bytes());
    out[16..20].copy_from_slice(&h4.to_be_bytes());
    out
}

fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1(key);
        k_block[..20].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    for &kb in &k_block {
        inner.push(kb ^ 0x36);
    }
    inner.extend_from_slice(msg);
    let inner_hash = sha1(&inner);

    let mut outer = [0u8; 84];
    for i in 0..64 {
        outer[i] = k_block[i] ^ 0x5C;
    }
    outer[64..84].copy_from_slice(&inner_hash);
    sha1(&outer)
}

/// Generates an RFC 6238 TOTP code and remaining validity seconds.
pub fn generate_totp(
    secret_b32: &str,
    now_secs: u64,
    digits: u32,
    period: u64,
) -> Option<(String, u64)> {
    let key = decode_base32(secret_b32)?;
    let p = period.max(10);
    let d = digits.clamp(6, 8);
    let counter = now_secs / p;
    let remaining = p - (now_secs % p);
    let mac = hmac_sha1(&key, &counter.to_be_bytes());
    let offset = (mac[19] & 0x0F) as usize;
    let binary = ((mac[offset] as u32 & 0x7F) << 24)
        | ((mac[offset + 1] as u32) << 16)
        | ((mac[offset + 2] as u32) << 8)
        | (mac[offset + 3] as u32);
    let modulo = 10u32.pow(d);
    let code = format!("{:0width$}", binary % modulo, width = d as usize);
    Some((code, remaining))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        if bytes[i] == b'+' {
            out.push(b' ');
        } else {
            out.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses a standard `otpauth://totp/Issuer:account?secret=...&issuer=...&digits=6&period=30` URI.
pub fn parse_otpauth_uri(raw: &str, id: u64) -> Result<TotpEntry, String> {
    let trimmed = raw.trim();
    if !trimmed.to_ascii_lowercase().starts_with("otpauth://totp/") {
        return Err("URI must start with otpauth://totp/".to_string());
    }
    let after_scheme = &trimmed["otpauth://totp/".len()..];
    let (label_raw, query_raw) = after_scheme
        .split_once('?')
        .ok_or_else(|| "Missing ?secret= parameter in otpauth URI.".to_string())?;
    let label = percent_decode(label_raw);
    let (mut issuer, account) = match label.split_once(':') {
        Some((iss, acc)) => (iss.trim().to_string(), acc.trim().to_string()),
        None => (String::new(), label.trim().to_string()),
    };

    let mut secret = String::new();
    let mut digits = 6u32;
    let mut period = 30u64;
    for pair in query_raw.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k.to_ascii_lowercase().as_str() {
                "secret" => secret = v.trim().to_ascii_uppercase(),
                "issuer" => {
                    let dec = percent_decode(v);
                    if !dec.trim().is_empty() {
                        issuer = dec.trim().to_string();
                    }
                }
                "digits" => {
                    if let Ok(d) = v.parse::<u32>() {
                        digits = d.clamp(6, 8);
                    }
                }
                "period" => {
                    if let Ok(p) = v.parse::<u64>() {
                        period = p.clamp(15, 120);
                    }
                }
                _ => {}
            }
        }
    }
    if decode_base32(&secret).is_none() {
        return Err("Invalid Base32 secret key.".to_string());
    }
    if issuer.is_empty() {
        issuer = if account.is_empty() {
            "Authenticator".to_string()
        } else {
            account.clone()
        };
    }
    Ok(TotpEntry {
        id,
        issuer,
        account,
        secret_b32: secret,
        digits,
        period,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_rfc6238_sha1_test_vector() {
        // RFC 6238 Appendix B: ASCII "12345678901234567890" -> Base32
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        let (code8, rem) = generate_totp(secret, 59, 8, 30).unwrap();
        assert_eq!(code8, "94287082");
        assert_eq!(rem, 1);

        let (code6, _) = generate_totp(secret, 59, 6, 30).unwrap();
        assert_eq!(code6, "287082");
    }

    #[test]
    fn parses_google_authenticator_otpauth_uri() {
        let uri = "otpauth://totp/Google%3Auser%40gmail.com?secret=JBSWY3DPEHPK3PXP&issuer=Google&digits=6&period=30";
        let entry = parse_otpauth_uri(uri, 1).unwrap();
        assert_eq!(entry.issuer, "Google");
        assert_eq!(entry.account, "user@gmail.com");
        assert_eq!(entry.secret_b32, "JBSWY3DPEHPK3PXP");
        assert_eq!(entry.digits, 6);
        assert_eq!(entry.period, 30);
    }
}
