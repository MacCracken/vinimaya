//! Mint/Burn — create or destroy units for internal economies.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

/// A mint operation — create new units of an asset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MintRequest {
    /// Unique identifier.
    pub id: Uuid,
    /// Target account to receive minted tokens.
    pub to: Uuid,
    /// Amount to mint.
    pub amount: u64,
    /// Asset to mint.
    pub asset: String,
    /// Reason for minting.
    pub reason: String,
    /// When requested.
    pub requested_at: DateTime<Utc>,
}

/// A burn operation — destroy units of an asset.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BurnRequest {
    /// Unique identifier.
    pub id: Uuid,
    /// Account to burn tokens from.
    pub from: Uuid,
    /// Amount to burn.
    pub amount: u64,
    /// Asset to burn.
    pub asset: String,
    /// Reason for burning.
    pub reason: String,
    /// When requested.
    pub requested_at: DateTime<Utc>,
}
