//! DPAPI-encrypted persistent storage for Vane Vault (`profiles/vane_vault.dat`).
//! Encrypts passwords, TOTP secrets, payment cards, and wallet addresses with
//! the signed-in Windows user account key (`CryptProtectData` / `CryptUnprotectData`).

use std::fs;
use std::path::Path;
use vane_core::VaultData;

const MAGIC: &[u8; 4] = b"VVLT";

#[cfg(windows)]
fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    use core::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: plain.len() as u32,
        pbData: plain.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    let desc: Vec<u16> = "Vane Vault\0".encode_utf16().collect();
    unsafe {
        if CryptProtectData(
            &input,
            desc.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        ) == 0
        {
            return Err("DPAPI CryptProtectData failed.".to_string());
        }
        let slice = core::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let out = slice.to_vec();
        LocalFree(output.pbData as *mut core::ffi::c_void);
        Ok(out)
    }
}

#[cfg(windows)]
fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    use core::ptr;
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: cipher.len() as u32,
        pbData: cipher.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    unsafe {
        if CryptUnprotectData(
            &input,
            ptr::null_mut(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        ) == 0
        {
            return Err("DPAPI CryptUnprotectData failed.".to_string());
        }
        let slice = core::slice::from_raw_parts(output.pbData, output.cbData as usize);
        let out = slice.to_vec();
        LocalFree(output.pbData as *mut core::ffi::c_void);
        Ok(out)
    }
}

#[cfg(not(windows))]
fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
    Ok(plain.to_vec())
}

#[cfg(not(windows))]
fn dpapi_unprotect(cipher: &[u8]) -> Result<Vec<u8>, String> {
    Ok(cipher.to_vec())
}

pub fn load_vault(path: &Path) -> VaultData {
    let Ok(raw) = fs::read(path) else {
        return VaultData::default();
    };
    if raw.len() <= 4 || &raw[..4] != MAGIC {
        return VaultData::default();
    }
    let Ok(plain) = dpapi_unprotect(&raw[4..]) else {
        return VaultData::default();
    };
    serde_json::from_slice(&plain).unwrap_or_default()
}

pub fn save_vault(path: &Path, vault: &VaultData) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let json = serde_json::to_vec(vault).map_err(|e| format!("Vault encode failed: {e}"))?;
    let cipher = dpapi_protect(&json)?;
    let mut blob = Vec::with_capacity(4 + cipher.len());
    blob.extend_from_slice(MAGIC);
    blob.extend_from_slice(&cipher);
    let tmp = path.with_extension("dat.tmp");
    fs::write(&tmp, &blob).map_err(|e| format!("Vault write failed: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Vault commit failed: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vane_core::TotpEntry;

    #[test]
    fn dpapi_round_trips_vault_data() {
        let tmp = std::env::temp_dir().join(format!("vane_vault_test_{}.dat", std::process::id()));
        let mut v = VaultData::default();
        let id = v.alloc_id();
        v.totp.push(TotpEntry {
            id,
            issuer: "GitHub".to_string(),
            account: "dev@example.com".to_string(),
            secret_b32: "JBSWY3DPEHPK3PXP".to_string(),
            digits: 6,
            period: 30,
        });
        save_vault(&tmp, &v).unwrap();
        let raw = fs::read(&tmp).unwrap();
        assert_eq!(&raw[..4], MAGIC);
        // Verify secret is encrypted at rest on Windows
        #[cfg(windows)]
        {
            let text = String::from_utf8_lossy(&raw);
            assert!(!text.contains("JBSWY3DPEHPK3PXP"));
        }
        let loaded = load_vault(&tmp);
        assert_eq!(loaded, v);
        let _ = fs::remove_file(&tmp);
    }
}
