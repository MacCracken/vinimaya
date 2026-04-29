//! Error types for vinimaya.

use thiserror::Error;

/// Errors that can occur during transactions.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum VinimayaError {
    /// Insufficient balance for the transfer.
    #[error("insufficient balance: have {available}, need {required}")]
    InsufficientBalance {
        /// Available amount.
        available: u64,
        /// Required amount.
        required: u64,
    },

    /// Transfer not found.
    #[error("transfer not found: {0}")]
    TransferNotFound(uuid::Uuid),

    /// Transfer is in an invalid state for the requested operation.
    #[error("invalid state transition: {from:?} -> {to:?}")]
    InvalidStateTransition {
        /// Current state.
        from: super::TransferStatus,
        /// Attempted state.
        to: super::TransferStatus,
    },

    /// Source and destination accounts are the same.
    #[error("self-transfer not permitted")]
    SelfTransfer,

    /// Zero-amount transfer.
    #[error("zero-amount transfer not permitted")]
    ZeroAmount,
}
