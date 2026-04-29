# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-04-03

### Added
- Initial scaffold
- `TransferRequest` and `TransferStatus` types (lite feature)
- `VinimayaError` error types
- `EscrowHold` and `EscrowStatus` (escrow feature)
- `ExchangeRate` (exchange feature)
- `MintRequest` and `BurnRequest` (mint feature)
- Feature gates: lite, escrow, exchange, mint, full
- Serde roundtrip tests for core types
