---
name: StatIdSetBool
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdSetBool

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
