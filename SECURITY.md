# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

Please report vulnerabilities to the maintainers privately.

## Security Architecture & Checklist

- **Reentrancy**: no external calls before state finalization in any ledger-mutating function
- **Integer overflow**: `i128` with checked arithmetic everywhere, no silent wraparound
- **Access control**: role-gated functions via a dedicated `roles.rs`
- **Upgradability**: Contracts are explicitly non-upgradable to ensure trustlessness.
- **Pausability**: Circuit-breaker `pause()` / `unpause()` gated to a multisig.

### CI/CD Requirements
- `cargo clippy -- -D warnings` runs on every PR.
- Property-based testing ensures `sum(debits) == sum(credits)`.
- `cargo audit` scheduled weekly.
