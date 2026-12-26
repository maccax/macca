---
name: StatIdGetBool
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdGetBool

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a boolean statistic into the output flag.

```lua
StatIdGetBool(statId: bytes[16]): (boolean, boolean)
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outBool` (boolean): Boolean stat value.

## Notes

Client only.

See also: StatIdIncrementInt, StatIdIncrementFloat, StatIdSetInt
