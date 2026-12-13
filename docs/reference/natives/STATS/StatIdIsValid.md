---
name: StatIdIsValid
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdIsValid

Validates the complete statistic identifier.

```lua
StatIdIsValid(statId: in<StatId>): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.

## Returns

True if the compound identifier resolves to a valid statistic.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdIsValid requires a typed game binding.
-- True if the compound identifier resolves to a valid statistic.
```

See also: StatIdGetFloat, StatIdGetInt, StatIdSetInt
