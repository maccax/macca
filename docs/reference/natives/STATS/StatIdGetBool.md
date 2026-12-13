---
name: StatIdGetBool
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdGetBool

Reads a boolean statistic into the output flag.

```lua
StatIdGetBool(statId: in<StatId>, outBool: out<boolean>): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `outBool` (out<boolean>): Writable boolean destination. The game writes one byte on success.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdGetBool requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: StatIdIncrementInt, StatIdIncrementFloat, StatIdSetInt
