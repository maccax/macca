---
name: StatIdSetFloat
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdSetFloat

Sets a floating-point statistic to an absolute value.

```lua
StatIdSetFloat(statId: in<StatId>, floatValue: number): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `floatValue` (number): New absolute single-precision value. Units and permitted gameplay range depend on the statistic.

## Returns

True when the statistic write succeeds.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdSetFloat requires a typed game binding.
-- True when the statistic write succeeds.
```

See also: StatIdSetBool, StatIdIncrementFloat, StatIdGetBool
