---
name: StatIdIncrementInt
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdIncrementInt

Adds a signed integer delta to a statistic.

```lua
StatIdIncrementInt(statId: in<StatId>, integerDelta: integer): void
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `integerDelta` (integer): Signed amount to add, in the statistic’s units. A delta of 1 increases a counter by one. Observed literals include 1.

## Returns

No return value.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdIncrementInt requires a typed game binding.
-- No return value.
```

See also: StatIdSetInt, StatIdGetBool, StatIdGetFloat
