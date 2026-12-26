---
name: StatIdGetFloat
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdGetFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a floating-point statistic into the output value.

```lua
StatIdGetFloat(statId: bytes[16]): (boolean, number)
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.

## Returns

- `success` (boolean): True on successful lookup. Read the output only after success.
- `outFloat` (number): Floating-point stat value.

## Notes

Client only.

See also: StatIdIsValid, StatIdSetInt, StatIdGetInt
