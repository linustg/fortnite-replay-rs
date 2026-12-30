//! AES-256-ECB decryption and Oodle decompression.

use std::panic::AssertUnwindSafe;

use aes::Aes256;
use aes::cipher::{BlockCipherDecrypt, KeyInit};

use crate::error::{Error, Result};

/// Far above any real chunk; protects against allocating absurd sizes for corrupt files.
const MAX_DECOMPRESSED: usize = 1 << 30;

pub(crate) fn decrypt(data: &[u8], key: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256::new_from_slice(key).map_err(|_| Error::MissingEncryptionKey)?;
    let mut out = data.to_vec();
    let (blocks, rest) = aes::Block::slice_as_chunks_mut(&mut out);
    if blocks.is_empty() || !rest.is_empty() {
        return Err(Error::Decryption);
    }
    cipher.decrypt_blocks(blocks);
    // PKCS#7: the last byte gives the number of padding bytes, all with that value.
    let pad = out[out.len() - 1] as usize;
    if !(1..=16).contains(&pad) || !out[out.len() - pad..].iter().all(|&b| b as usize == pad) {
        return Err(Error::Decryption);
    }
    out.truncate(out.len() - pad);
    Ok(out)
}

pub(crate) fn decompress(data: &[u8], decompressed_len: usize) -> Result<Vec<u8>> {
    if decompressed_len > MAX_DECOMPRESSED {
        return Err(Error::Malformed("decompressed size too large"));
    }
    let mut out = vec![0; decompressed_len];
    // The decompressor has assertions that corrupt data can trigger. Nothing it
    // touched is used after a panic, so unwinding out of it is fine.
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        oozextract::Extractor::new().read_from_slice(data, &mut out).map_err(|e| e.to_string())
    }));
    let written = result.unwrap_or_else(|_| Err("corrupt data".into())).map_err(Error::Decompression)?;
    if written != decompressed_len {
        return Err(Error::Decompression(format!("expected {decompressed_len} bytes, got {written}")));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decrypts_fips_197_vector() {
        // Appendix C.3 of FIPS 197. The plaintext does not end in valid padding.
        let key: Vec<u8> = (0..32).collect();
        let cipher = [0x8e, 0xa2, 0xb7, 0xca, 0x51, 0x67, 0x45, 0xbf, 0xea, 0xfc, 0x49, 0x90, 0x4b, 0x49, 0x60, 0x89];
        assert_eq!(decrypt(&cipher, &key), Err(Error::Decryption));
        let mut block = aes::Block::from(cipher);
        Aes256::new_from_slice(&key).unwrap().decrypt_block(&mut block);
        assert_eq!(block[..4], [0x00, 0x11, 0x22, 0x33]);
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(decrypt(&[0; 15], &[0; 32]), Err(Error::Decryption));
        assert_eq!(decrypt(&[], &[0; 32]), Err(Error::Decryption));
        assert_eq!(decrypt(&[0; 16], &[0; 31]), Err(Error::MissingEncryptionKey));
        assert!(decompress(&[0xff; 40], 100).is_err());
        assert!(decompress(&[], usize::MAX).is_err());
    }
}
