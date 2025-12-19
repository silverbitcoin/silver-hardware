//! Key management for hardware wallets

use crate::errors::{HardwareError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Key information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyInfo {
    /// Key path (BIP32 derivation path)
    pub path: String,
    
    /// Public key
    pub public_key: Vec<u8>,
    
    /// Address
    pub address: String,
    
    /// Key type
    pub key_type: KeyType,
}

/// Key type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyType {
    /// Secp256k1 key
    Secp256k1,
    
    /// Ed25519 key
    Ed25519,
    
    /// Post-quantum key
    PostQuantum,
}

/// Key manager for hardware wallets
pub struct KeyManager {
    /// Cached keys
    keys: HashMap<String, KeyInfo>,
}

impl KeyManager {
    /// Create a new key manager
    pub fn new() -> Self {
        Self {
            keys: HashMap::new(),
        }
    }
    
    /// Add a key
    pub fn add_key(&mut self, key_info: KeyInfo) -> Result<()> {
        if key_info.path.is_empty() {
            return Err(HardwareError::InvalidKeyPath);
        }
        
        self.keys.insert(key_info.path.clone(), key_info);
        Ok(())
    }
    
    /// Get a key
    pub fn get_key(&self, path: &str) -> Result<KeyInfo> {
        self.keys
            .get(path)
            .cloned()
            .ok_or(HardwareError::InvalidKeyPath)
    }
    
    /// List all keys
    pub fn list_keys(&self) -> Vec<KeyInfo> {
        self.keys.values().cloned().collect()
    }
    
    /// Remove a key
    pub fn remove_key(&mut self, path: &str) -> Result<()> {
        self.keys
            .remove(path)
            .ok_or(HardwareError::InvalidKeyPath)?;
        Ok(())
    }
    
    /// Derive a key
    pub fn derive_key(
        &mut self,
        parent_path: &str,
        index: u32,
        key_type: KeyType,
    ) -> Result<KeyInfo> {
        // Derive child key from parent
        let child_path = format!("{}/{}", parent_path, index);
        
        // Generate public key (in real implementation, this would use hardware wallet)
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(child_path.as_bytes());
        hasher.update(&index.to_le_bytes());
        
        let public_key = hasher.finalize().as_bytes().to_vec();
        
        // Generate address
        let address = format!("silver_{}", hex::encode(&public_key[..8]));
        
        let key_info = KeyInfo {
            path: child_path,
            public_key,
            address,
            key_type,
        };
        
        self.add_key(key_info.clone())?;
        Ok(key_info)
    }
}

impl Default for KeyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_key_manager_creation() {
        let manager = KeyManager::new();
        assert_eq!(manager.list_keys().len(), 0);
    }
    
    #[test]
    fn test_add_key() {
        let mut manager = KeyManager::new();
        let key_info = KeyInfo {
            path: "m/44'/0'/0'/0/0".to_string(),
            public_key: vec![1; 32],
            address: "silver_abc123".to_string(),
            key_type: KeyType::Secp256k1,
        };
        
        assert!(manager.add_key(key_info).is_ok());
        assert_eq!(manager.list_keys().len(), 1);
    }
    
    #[test]
    fn test_derive_key() {
        let mut manager = KeyManager::new();
        let key_info = manager.derive_key("m/44'/0'/0'", 0, KeyType::Secp256k1);
        assert!(key_info.is_ok());
    }
}
