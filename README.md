# StellarPay Protocol & StreamFlow Protocol

![Architecture](https://via.placeholder.com/800x400?text=StellarPay+%26+StreamFlow+Architecture)

A connected Soroban-native banking primitive suite:
- **StellarPay Protocol**: Double-entry ledger payments with holds, reversals, and compliance hooks.
- **StreamFlow Protocol**: Real-time per-second payment streaming.

Built to interoperate as one system on the Stellar network.

## Why Stellar/Soroban?

Soroban's resource-metering model and native multi-asset support are perfectly suited to a ledger-heavy design like StellarPay. State bloat is handled securely, and the deterministic fees provide guarantees necessary for banking primitives.

## Features
- **Double-Entry Accounting**: Full audit trails for all state mutations.
- **Holds & Reversals**: Real-world payment primitives out of the box.
- **Continuous Settlement**: Sub-second vesting and payroll without keeper dependency for correctness.

## Build Order
See [Implementation Plan](implementation_plan.md) for details.
