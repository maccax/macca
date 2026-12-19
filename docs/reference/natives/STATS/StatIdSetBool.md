---
name: StatIdSetBool
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdSetBool

Sets a boolean statistic.

```lua
StatIdSetBool(statId: bytes[16], boolValue: boolean): boolean
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.
- `boolValue` (boolean): New absolute value, true or false, for a boolean statistic.

## Returns

True when the statistic write succeeds.

## Notes

Client only.

See also: StatIdSetFloat, StatIdIncrementFloat, StatIdGetBool
