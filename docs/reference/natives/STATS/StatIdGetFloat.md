---
name: StatIdGetFloat
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdGetFloat

Reads a floating-point statistic into the output value.

```lua
StatIdGetFloat(statId: in<StatId>, outFloat: out<float32>): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `outFloat` (out<float32>): Writable single-precision result. The statistic determines the unit.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdGetFloat requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: StatIdIsValid, StatIdSetInt, StatIdGetInt
