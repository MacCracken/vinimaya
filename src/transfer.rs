//! Transfer — the core primitive. Move value from A to B.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// A request to transfer value from one account to another.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TransferRequest {
    /// Unique identifier for this transfer.
    pub id: Uuid,
    /// Source account.
    pub from: Uuid,
    /// Destination account.
    pub to: Uuid,
    /// Amount to transfer (in smallest unit).
    pub amount: u64,
    /// Asset identifier (e.g., "AGNOS:credit").
    pub asset: String,
    /// When the transfer was requested.
    pub requested_at: DateTime<Utc>,
}

impl TransferRequest {
    /// Create a new transfer request.
    #[must_use]
    pub fn new(from: Uuid, to: Uuid, amount: u64, asset: &str) -> Self {
        Self {
            id: Uuid::new_v4(),
            from,
            to,
            amount,
            asset: asset.to_string(),
            requested_at: Utc::now(),
        }
    }
}

/// The status of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TransferStatus {
    /// Transfer requested but not yet processed.
    Pending,
    /// Transfer is being processed.
    Processing,
    /// Transfer completed and settled.
    Settled,
    /// Transfer was rejected (insufficient funds, unauthorized, etc.).
    Rejected,
    /// Transfer was cancelled before settlement.
    Cancelled,
}

impl TransferStatus {
    /// Returns true if the transfer is in a terminal state.
    #[must_use]
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Settled | Self::Rejected | Self::Cancelled)
    }
}
