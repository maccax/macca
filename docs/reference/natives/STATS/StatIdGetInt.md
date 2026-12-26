---
name: StatIdGetInt
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdGetInt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the integer value of a compound statistic.

```lua
StatIdGetInt(statId: bytes[16]): (boolean, integer)
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outInteger` (integer): Integer stat value.

## Notes

Client only.

See also: StatIdIsValid, StatIdGetFloat, StatIdSetInt
