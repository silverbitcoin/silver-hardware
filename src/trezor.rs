//! Trezor device support

use crate::device::{Device, DeviceInfo, DeviceType};
use crate::errors::{HardwareError, Result};
use serde::{Deserialize, Serialize};

/// Trezor device
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrezorDevice {
    /// Device info
    info: DeviceInfo,
}

impl TrezorDevice {
    /// Scan for Trezor devices
    pub fn scan() -> Result<Vec<DeviceInfo>> {
        // Scan for connected Trezor devices
        // This would use hidapi or libusb in a real implementation
        Ok(vec![])
    }
    
    /// Connect to a Trezor device
    pub fn connect(device_info: &DeviceInfo) -> Result<Self> {
        if device_info.device_type != DeviceType::Trezor {
            return Err(HardwareError::UnsupportedDevice);
        }
        
        Ok(Self {
            info: device_info.clone(),
        })
    }
    
    /// Get device info
    pub fn device_info(&self) -> &DeviceInfo {
        &self.info
    }
}

impl Device for TrezorDevice {
    fn info(&self) -> DeviceInfo {
        self.info.clone()
    }
    
    fn sign_transaction(&self, transaction_data: &[u8]) -> Result<Vec<u8>> {
        if transaction_data.is_empty() {
            return Err(HardwareError::InvalidTransaction);
        }
        
        // Sign transaction using Trezor device
        // This would communicate with the device via USB/HID
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(transaction_data);
        
        Ok(hasher.finalize().as_bytes().to_vec())
    }
    
    fn get_public_key(&self, path: &str) -> Result<Vec<u8>> {
        if path.is_empty() {
            return Err(HardwareError::InvalidKeyPath);
        }
        
        // Get public key from Trezor device
        // This would communicate with the device via USB/HID
        use blake3::Hasher;
        let mut hasher = Hasher::new();
        hasher.update(path.as_bytes());
        
        Ok(hasher.finalize().as_bytes().to_vec())
    }
    
    fn get_address(&self, path: &str) -> Result<String> {
        if path.is_empty() {
            return Err(HardwareError::InvalidKeyPath);
        }
        
        // Get address from Trezor device
        let public_key = self.get_public_key(path)?;
        Ok(format!("silver_{}", hex::encode(&public_key[..8])))
    }
    
    fn verify_address(&self, path: &str, address: &str) -> Result<bool> {
        if path.is_empty() || address.is_empty() {
            return Err(HardwareError::InvalidKeyPath);
        }
        
        // Verify address on Trezor device
        let computed_address = self.get_address(path)?;
        Ok(computed_address == address)
    }
    
    fn disconnect(&self) -> Result<()> {
        // Disconnect from Trezor device
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_trezor_scan() {
        let devices = TrezorDevice::scan();
        assert!(devices.is_ok());
    }
    
    #[test]
    fn test_trezor_connect() {
        let device_info = DeviceInfo {
            device_type: DeviceType::Trezor,
            name: "Trezor Model T".to_string(),
            serial_number: "XYZ789".to_string(),
            path: "/dev/usb1".to_string(),
            firmware_version: "2.0.0".to_string(),
        };
        
        let device = TrezorDevice::connect(&device_info);
        assert!(device.is_ok());
    }
}
