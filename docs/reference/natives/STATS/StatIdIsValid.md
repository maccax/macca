---
name: StatIdIsValid
kind: native
category: STATS
status: experimental
confidence: verified
---

# StatIdIsValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Validates the complete statistic identifier.

```lua
StatIdIsValid(statId: bytes[16]): boolean
```

## Parameters

- `statId` (bytes[16]): Stat ID made up of three 32-bit words.

## Returns

True if the compound identifier resolves to a valid statistic.

## Notes

Client only.

See also: StatIdGetFloat, StatIdGetInt, StatIdSetInt
