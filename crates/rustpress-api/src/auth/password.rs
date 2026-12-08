use anyhow::{anyhow, Result};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use password_hash::SaltString;
use rand_core::OsRng;

const PHPASS_ITOA64: &str = "./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow!("argon2 hash error: {e}"))?
        .to_string();
    Ok(hash)
}

/// Verifies modern Argon2id hashes and legacy WordPress phpass ($P$/$H$) hashes.
pub fn verify_password(password: &str, stored_hash: &str) -> Result<bool> {
    if stored_hash.starts_with("$argon2") {
        let parsed =
            PasswordHash::new(stored_hash).map_err(|e| anyhow!("invalid argon2 hash: {e}"))?;
        return Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok());
    }
    if stored_hash.starts_with("$P$") || stored_hash.starts_with("$H$") {
        return Ok(verify_phpass(password, stored_hash));
    }
    if stored_hash.len() == 32 && stored_hash.chars().all(|c| c.is_ascii_hexdigit()) {
        let digest = format!("{:x}", md5::compute(password.as_bytes()));
        return Ok(constant_time_eq(digest.as_bytes(), stored_hash.to_lowercase().as_bytes()));
    }
    Err(anyhow!("unsupported password hash format"))
}

pub fn needs_rehash(stored_hash: &str) -> bool {
    !stored_hash.starts_with("$argon2")
}

fn verify_phpass(password: &str, stored_hash: &str) -> bool {
    let Some(computed) = phpass_crypt_private(password.as_bytes(), stored_hash) else {
        return false;
    };
    if computed.len() != stored_hash.len() {
        return false;
    }
    constant_time_eq(computed.as_bytes(), stored_hash.as_bytes())
}

fn phpass_crypt_private(password: &[u8], setting: &str) -> Option<String> {
    let bytes = setting.as_bytes();
    if bytes.len() < 12 {
        return None;
    }
    let itoa = PHPASS_ITOA64.as_bytes();
    let count_log2 = itoa.iter().position(|&c| c == bytes[3])? as u32;
    if !(7..=30).contains(&count_log2) {
        return None;
    }
    let count = 1u64.checked_shl(count_log2)? as usize;
    let salt = &bytes[4..12];

    let mut hash = md5_digest(&[salt, password].concat());
    for _ in 0..count {
        let mut data = Vec::with_capacity(hash.len() + password.len());
        data.extend_from_slice(&hash);
        data.extend_from_slice(password);
        hash = md5_digest(&data);
    }

    let mut out = String::with_capacity(34);
    out.push_str(&setting[0..12]);
    out.push_str(&encode64(&hash, 16));
    Some(out)
}

fn md5_digest(data: &[u8]) -> [u8; 16] {
    md5::compute(data).0
}

fn encode64(input: &[u8], count: usize) -> String {
    let itoa = PHPASS_ITOA64.as_bytes();
    let mut out = String::new();
    let mut i: usize = 0;
    while i < count {
        let mut value = u32::from(input[i]);
        i += 1;
        out.push(itoa[(value & 0x3f) as usize] as char);

        if i < count {
            value |= u32::from(input[i]) << 8;
        }
        out.push(itoa[((value >> 6) & 0x3f) as usize] as char);
        if i >= count {
            break;
        }
        i += 1;

        if i < count {
            value |= u32::from(input[i]) << 16;
        }
        out.push(itoa[((value >> 12) & 0x3f) as usize] as char);
        if i >= count {
            break;
        }
        i += 1;

        out.push(itoa[((value >> 18) & 0x3f) as usize] as char);
    }
    out
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2_hash_round_trip() {
        let hash = hash_password("secret123").expect("hash");
        assert!(verify_password("secret123", &hash).expect("verify"));
        assert!(!verify_password("wrong", &hash).expect("verify"));
        assert!(!needs_rehash(&hash));
    }

    #[test]
    fn phpass_public_vector() {
        // Vectors generated with the reference phpass algorithm (iterative MD5, itoa64 alphabet).
        let hash = "$P$612345678U1QdGJQj/LH52EnuhEn170";
        assert!(verify_password("password", hash).expect("verify"));
        assert!(!verify_password("wrong", hash).expect("verify"));
        assert!(needs_rehash(hash));

        let hash2 = "$P$9abcdefghBVYIOfKBA.KCGNwt9u.DV0";
        assert!(verify_password("hello world", hash2).expect("verify"));
    }

    #[test]
    fn legacy_md5_is_supported() {
        let hash = format!("{:x}", md5::compute(b"hello"));
        assert!(verify_password("hello", &hash).expect("verify"));
        assert!(needs_rehash(&hash));
    }
}
