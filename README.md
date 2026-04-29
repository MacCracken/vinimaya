# Vinimaya

**Vinimaya** (Sanskrit: विनिमय — exchange, barter) — Transaction layer for AGNOS.

Vinimaya is the verb, not the noun. It moves value from A to B. It doesn't know what's being traded or why. It only knows: this left here, that arrived there, the books balance.

## Separation of Concerns

| Crate | Responsibility |
|-------|---------------|
| **mudra** | Defines what value IS (tokens, assets, accounts) |
| **vinimaya** | Moves value (transfers, escrow, settlement) |
| **libro** | Records that it moved (audit chain) |
| **sigil** | Authorizes the movement (cryptographic proof) |

## Feature Gates

- `lite` (default) — Transfer, Balance, Settle for a single asset type
- `escrow` — Hold value pending a condition
- `exchange` — Multi-asset conversion with exchange rates
- `mint` — Create/destroy units for internal economies
- `full` — All of the above

## Usage

```toml
[dependencies]
vinimaya = { git = "https://github.com/MacCracken/vinimaya" }
```

## License

GPL-3.0-only
