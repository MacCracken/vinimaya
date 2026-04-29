//! Exchange — multi-asset conversion.

use serde::{Deserialize, Serialize};

/// An exchange rate between two asset types.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExchangeRate {
    /// Source asset (e.g., "AGNOS:credit").
    pub from_asset: String,
    /// Destination asset (e.g., "compute:hour").
    pub to_asset: String,
    /// Rate: 1 unit of from_asset = rate units of to_asset.
    pub rate: f64,
}
