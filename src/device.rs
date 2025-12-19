//! Hardware device abstraction

use serde::{Deserialize, Serialize};
use crate::errors::Result;

/// Device type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceType {
    /// Ledger device
    Ledger,
    
    /// Trezor device
    Trezor,
    
    /// Generic HID device
    Generic,
}

/// Device information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Device type
    pub device_type: DeviceType,
    
    /// Device name
    pub name: String,
    
    /// Device serial number
    pub serial_number: String,
    
    /// Device path
    pub path: String,
    
    /// Firmware version
    pub firmware_version: String,
}

/// Hardware device trait
pub trait Device: Send + Sync {
    /// Get device info
    fn info(&self) -> DeviceInfo;
    
    /// Sign a transaction
    fn sign_transaction(&self, transaction_data: &[u8]) -> Result<Vec<u8>>;
    
    /// Get public key
    fn get_public_key(&self, path: &str) -> Result<Vec<u8>>;
    
    /// Get address
    fn get_address(&self, path: &str) -> Result<String>;
    
    /// Verify address
    fn verify_address(&self, path: &str, address: &str) -> Result<bool>;
    
    /// Disconnect
    fn disconnect(&self) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_device_type() {
        assert_eq!(DeviceType::Ledger, DeviceType::Ledger);
        assert_ne!(DeviceType::Ledger, DeviceType::Trezor);
    }
    
    #[test]
    fn test_device_info_creation() {
        let info = DeviceInfo {
            device_type: DeviceType::Ledger,
            name: "Ledger Nano S".to_string(),
            serial_number: "ABC123".to_string(),
            path: "/dev/usb0".to_string(),
            firmware_version: "1.0.0".to_string(),
        };
        
        assert_eq!(info.device_type, DeviceType::Ledger);
    }
}
