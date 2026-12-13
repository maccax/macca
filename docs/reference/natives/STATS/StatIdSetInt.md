---
name: StatIdSetInt
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdSetInt

Sets an integer statistic to an absolute value.

```lua
StatIdSetInt(statId: in<StatId>, integerValue: integer): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `integerValue` (integer): New absolute signed value. Valid gameplay limits depend on the statistic.

## Returns

True when the statistic write succeeds.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdSetInt requires a typed game binding.
-- True when the statistic write succeeds.
```

See also: StatIdIncrementInt, StatIdGetFloat, StatIdIsValid
