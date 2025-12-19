//! Error types for hardware wallet support

use thiserror::Error;

/// Hardware wallet errors
#[derive(Error, Debug, Clone)]
pub enum HardwareError {
    #[error("No device connected")]
    NoDeviceConnected,
    
    #[error("Device not found")]
    DeviceNotFound,
    
    #[error("Unsupported device")]
    UnsupportedDevice,
    
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    
    #[error("Communication error: {0}")]
    CommunicationError(String),
    
    #[error("Invalid transaction")]
    InvalidTransaction,
    
    #[error("Signing failed: {0}")]
    SigningFailed(String),
    
    #[error("Invalid key path")]
    InvalidKeyPath,
    
    #[error("Device locked")]
    DeviceLocked,
    
    #[error("User rejected")]
    UserRejected,
    
    #[error("Firmware error: {0}")]
    FirmwareError(String),
    
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    #[error("Cryptographic error: {0}")]
    CryptoError(String),
}

/// Result type for hardware wallet operations
pub type Result<T> = std::result::Result<T, HardwareError>;
