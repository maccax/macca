---
name: StatIdSetBool
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdSetBool

Sets a boolean statistic.

```lua
StatIdSetBool(statId: in<StatId>, boolValue: boolean): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `boolValue` (boolean): New absolute value, true or false, for a boolean statistic.

## Returns

True when the statistic write succeeds.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdSetBool requires a typed game binding.
-- True when the statistic write succeeds.
```

See also: StatIdSetFloat, StatIdIncrementFloat, StatIdGetBool
