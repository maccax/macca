---
name: StatIdIncrementFloat
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdIncrementFloat

Adds a floating-point delta to a statistic.

```lua
StatIdIncrementFloat(statId: in<StatId>, floatDelta: number): void
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `floatDelta` (number): Single-precision amount to add, in the units of this statistic.

## Returns

No return value.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdIncrementFloat requires a typed game binding.
-- No return value.
```

See also: StatIdSetBool, StatIdSetFloat, StatIdGetBool
