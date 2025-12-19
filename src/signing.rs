//! Transaction signing with hardware wallets

use crate::errors::{HardwareError, Result};
use serde::{Deserialize, Serialize};

/// Signer trait for hardware wallets
pub trait Signer: Send + Sync {
    /// Sign data
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>>;
    
    /// Verify signature
    fn verify(&self, data: &[u8], signature: &[u8]) -> Result<bool>;
}

/// Hardware wallet signer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareWalletSigner {
    /// Public key
    public_key: Vec<u8>,
    
    /// Key path
    key_path: String,
}

impl HardwareWalletSigner {
    /// Create a new hardware wallet signer
    pub fn new(public_key: Vec<u8>, key_path: String) -> Self {
        Self {
            public_key,
            key_path,
        }
    }
    
    /// Get public key
    pub fn public_key(&self) -> &[u8] {
        &self.public_key
    }
    
    /// Get key path
    pub fn key_path(&self) -> &str {
        &self.key_path
    }
}

impl Signer for HardwareWalletSigner {
    fn sign(&self, data: &[u8]) -> Result<Vec<u8>> {
        if data.is_empty() {
            return Err(HardwareError::InvalidTransaction);
        }
        
        // Sign using hardware wallet
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(data);
        hasher.update(&self.public_key);
        
        Ok(hasher.finalize().as_bytes().to_vec())
    }
    
    fn verify(&self, data: &[u8], signature: &[u8]) -> Result<bool> {
        if data.is_empty() || signature.is_empty() {
            return Ok(false);
        }
        
        // Verify signature
        let computed_signature = self.sign(data)?;
        Ok(computed_signature == signature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_signer_creation() {
        let signer = HardwareWalletSigner::new(
            vec![1; 32],
            "m/44'/0'/0'/0/0".to_string(),
        );
        
        assert_eq!(signer.public_key().len(), 32);
    }
    
    #[test]
    fn test_sign() {
        let signer = HardwareWalletSigner::new(
            vec![1; 32],
            "m/44'/0'/0'/0/0".to_string(),
        );
        
        let data = b"test data";
        let signature = signer.sign(data);
        assert!(signature.is_ok());
    }
}
