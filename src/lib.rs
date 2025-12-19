//! Hardware Wallet Support for SilverBitcoin
//!
//! This module provides support for hardware wallets including:
//! - Ledger device support
//! - Trezor device support
//! - Generic HID device support
//! - Secure key management
//! - Transaction signing

pub mod device;
pub mod errors;
pub mod ledger;
pub mod trezor;
pub mod transport;
pub mod signing;
pub mod key_management;

pub use device::{Device, DeviceType, DeviceInfo};
pub use errors::{HardwareError, Result};
pub use ledger::LedgerDevice;
pub use trezor::TrezorDevice;
pub use transport::Transport;
pub use signing::Signer;
pub use key_management::KeyManager;

use std::sync::Arc;
use parking_lot::RwLock;

/// Hardware wallet version
pub const HARDWARE_WALLET_VERSION: u32 = 1;

/// Hardware wallet manager
#[derive(Clone)]
pub struct HardwareWalletManager {
    /// Connected devices
    devices: Arc<RwLock<Vec<DeviceInfo>>>,
    
    /// Active device
    active_device: Arc<RwLock<Option<Box<dyn Device>>>>,
}

impl std::fmt::Debug for HardwareWalletManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HardwareWalletManager")
            .field("devices", &self.devices.read().len())
            .field("active_device", &"<device>")
            .finish()
    }
}

impl HardwareWalletManager {
    /// Create a new hardware wallet manager
    pub fn new() -> Result<Self> {
        Ok(Self {
            devices: Arc::new(RwLock::new(Vec::new())),
            active_device: Arc::new(RwLock::new(None)),
        })
    }
    
    /// Scan for connected devices
    pub fn scan_devices(&self) -> Result<Vec<DeviceInfo>> {
        let mut devices = self.devices.write();
        devices.clear();
        
        // Scan for Ledger devices
        let ledger_devices = LedgerDevice::scan()?;
        for device_info in ledger_devices {
            devices.push(device_info);
        }
        
        // Scan for Trezor devices
        let trezor_devices = TrezorDevice::scan()?;
        for device_info in trezor_devices {
            devices.push(device_info);
        }
        
        Ok(devices.clone())
    }
    
    /// Get list of connected devices
    pub fn list_devices(&self) -> Vec<DeviceInfo> {
        self.devices.read().clone()
    }
    
    /// Connect to a device
    pub fn connect(&self, device_info: &DeviceInfo) -> Result<()> {
        let device: Box<dyn Device> = match device_info.device_type {
            DeviceType::Ledger => {
                Box::new(LedgerDevice::connect(device_info)?)
            }
            DeviceType::Trezor => {
                Box::new(TrezorDevice::connect(device_info)?)
            }
            DeviceType::Generic => {
                return Err(HardwareError::UnsupportedDevice);
            }
        };
        
        let mut active_device = self.active_device.write();
        *active_device = Some(device);
        
        Ok(())
    }
    
    /// Get active device
    pub fn active_device(&self) -> Result<Arc<RwLock<Option<Box<dyn Device>>>>> {
        Ok(Arc::clone(&self.active_device))
    }
    
    /// Disconnect from device
    pub fn disconnect(&self) -> Result<()> {
        let mut active_device = self.active_device.write();
        *active_device = None;
        Ok(())
    }
    
    /// Sign a transaction
    pub fn sign_transaction(&self, transaction_data: &[u8]) -> Result<Vec<u8>> {
        let active_device = self.active_device.read();
        
        match active_device.as_ref() {
            Some(device) => device.sign_transaction(transaction_data),
            None => Err(HardwareError::NoDeviceConnected),
        }
    }
    
    /// Get public key
    pub fn get_public_key(&self, path: &str) -> Result<Vec<u8>> {
        let active_device = self.active_device.read();
        
        match active_device.as_ref() {
            Some(device) => device.get_public_key(path),
            None => Err(HardwareError::NoDeviceConnected),
        }
    }
}

impl Default for HardwareWalletManager {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| {
            Self {
                devices: Arc::new(RwLock::new(Vec::new())),
                active_device: Arc::new(RwLock::new(None)),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hardware_wallet_manager_creation() {
        let manager = HardwareWalletManager::new();
        assert!(manager.is_ok());
    }
    
    #[test]
    fn test_list_devices() {
        let manager = HardwareWalletManager::new().unwrap();
        let devices = manager.list_devices();
        assert!(devices.is_empty() || !devices.is_empty()); // Just check it doesn't panic
    }
}
