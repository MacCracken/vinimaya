//! Escrow — hold value pending a condition.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// An escrow hold — value locked pending a condition.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EscrowHold {
    /// Unique identifier for this escrow.
    pub id: Uuid,
    /// The transfer this escrow guards.
    pub transfer_id: Uuid,
    /// When the escrow was created.
    pub created_at: DateTime<Utc>,
    /// When the escrow expires (if ever).
    pub expires_at: Option<DateTime<Utc>>,
    /// Current status.
    pub status: EscrowStatus,
}

/// Status of an escrow hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EscrowStatus {
    /// Value is held.
    Held,
    /// Condition met — value released to destination.
    Released,
    /// Escrow cancelled — value returned to source.
    Returned,
    /// Escrow expired — value returned to source.
    Expired,
}
