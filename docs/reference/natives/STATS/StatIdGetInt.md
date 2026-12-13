---
name: StatIdGetInt
kind: native
category: STATS
status: experimental
confidence: probable
---

# StatIdGetInt

Reads the integer value of a compound statistic.

```lua
StatIdGetInt(statId: in<StatId>, outInteger: out<int32>): boolean
```

## Parameters

- `statId` (in<StatId>): Compound statistic key passed by reference. Three successive 32-bit words select the record. A nonzero third word undergoes a separate lookup.
- `outInteger` (out<int32>): Writable signed 32-bit result. Consume the value after a successful read.

## Returns

True on successful lookup. Read the output only after success.

## Notes

Research signature. Reference parameters describe game values. This version has no named Lua binding for the complete operation.

## Example

```lua
-- StatIdGetInt requires a typed game binding.
-- True on successful lookup. Read the output only after success.
```

See also: StatIdIsValid, StatIdGetFloat, StatIdSetInt
