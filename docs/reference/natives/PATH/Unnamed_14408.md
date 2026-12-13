---
name: Unnamed_14408
kind: native
category: PATH
status: experimental
confidence: probable
---

# Unnamed_14408

Queries a simulated route with a floating-point input and two caller-owned outputs.

```lua
Unnamed_14408(routeId: integer, amount: number, firstOutput: output pointer, secondOutput: output pointer): void
```

## Parameters

- `routeId` (integer): 32-bit integer. Its domain is unconfirmed.
- `amount` (number): Single-precision value. Its unit and bounds are unknown. Observed: 1.0.
- `firstOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.
- `secondOutput` (output pointer): Writable caller-owned storage. Its layout must match the operation.

## Returns

No return value.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_14408` is a placeholder. An idea? Open an issue.
