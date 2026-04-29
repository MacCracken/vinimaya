//! # Vinimaya — Transaction Layer
//!
//! Vinimaya (Sanskrit: विनिमय — exchange, barter) is the transaction
//! primitive for the AGNOS ecosystem. It moves value from A to B.
//!
//! Vinimaya is the verb, not the noun. It doesn't know what's being
//! traded or why. It only knows: this left here, that arrived there,
//! the books balance.
//!
//! ## Separation of Concerns
//!
//! - **mudra** defines what value IS (tokens, assets, accounts)
//! - **vinimaya** moves value (transfers, escrow, settlement)
//! - **libro** records that it moved (audit chain)
//! - **sigil** authorizes the movement (cryptographic proof)
//!
//! ## Feature Gates
//!
//! - `lite` (default) — Transfer, Balance, Settle for a single asset type
//! - `escrow` — Hold value pending a condition
//! - `exchange` — Multi-asset conversion with exchange rates
//! - `mint` — Create/destroy units for internal economies
//! - `full` — All of the above

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::panic)]
#![warn(missing_docs)]

mod transfer;
mod error;

#[cfg(feature = "escrow")]
mod escrow;

#[cfg(feature = "exchange")]
mod exchange;

#[cfg(feature = "mint")]
mod mint;

pub use transfer::*;
pub use error::*;

#[cfg(feature = "escrow")]
pub use escrow::*;

#[cfg(feature = "exchange")]
pub use exchange::*;

#[cfg(feature = "mint")]
pub use mint::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transfer_request_serde_roundtrip() {
        let req = TransferRequest::new(
            uuid::Uuid::new_v4(),
            uuid::Uuid::new_v4(),
            1000,
            "AGNOS:credit",
        );
        let json = serde_json::to_string(&req).unwrap();
        let back: TransferRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req.amount, back.amount);
        assert_eq!(req.asset, back.asset);
    }

    #[test]
    fn test_transfer_status_lifecycle() {
        let status = TransferStatus::Pending;
        assert!(!status.is_final());
        let status = TransferStatus::Settled;
        assert!(status.is_final());
    }
}
