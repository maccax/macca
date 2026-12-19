---
name: StatIdIncrementFloat
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdIncrementFloat

Adds a floating-point delta to a statistic.

```lua
StatIdIncrementFloat(statId: bytes[16], floatDelta: number): void
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.
- `floatDelta` (number): Single-precision amount to add, in the units of this statistic.

## Returns

No return value.

## Notes

Client only.

See also: StatIdSetBool, StatIdSetFloat, StatIdGetBool
