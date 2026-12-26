---
name: StatIdSetInt
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdSetInt

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets an integer statistic to an absolute value.

```lua
StatIdSetInt(statId: bytes[16], integerValue: integer): boolean
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.
- `integerValue` (integer): New absolute signed value. Valid gameplay limits depend on the statistic.

## Returns

True when the statistic write succeeds.

## Notes

Client only.

See also: StatIdIncrementInt, StatIdGetFloat, StatIdIsValid
