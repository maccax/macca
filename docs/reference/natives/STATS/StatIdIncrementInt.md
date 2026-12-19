---
name: StatIdIncrementInt
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdIncrementInt

Adds a signed integer delta to a statistic.

```lua
StatIdIncrementInt(statId: bytes[16], integerDelta: integer): void
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.
- `integerDelta` (integer): Signed amount to add, in the statistic's units. A delta of 1 increases a counter by one.

## Returns

No return value.

## Notes

Client only.

See also: StatIdSetInt, StatIdGetBool, StatIdGetFloat
