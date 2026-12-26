---
name: StatIdSetFloat
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdSetFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a floating-point statistic to an absolute value.

```lua
StatIdSetFloat(statId: bytes[16], floatValue: number): boolean
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.
- `floatValue` (number): New absolute single-precision value. Units and permitted gameplay range depend on the statistic.

## Returns

True when the statistic write succeeds.

## Notes

Client only.

See also: StatIdSetBool, StatIdIncrementFloat, StatIdGetBool
