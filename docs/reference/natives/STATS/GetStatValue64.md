---
name: GetStatValue64
kind: native
category: STATS
status: experimental
confidence: verified
---

# GetStatValue64

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads eight bytes from a statistic selected by its descriptor. The boolean reports whether the read succeeded.

```lua
GetStatValue64(statDescriptor: bytes[16]): (boolean, int64)
```

## Parameters

- `statDescriptor` (bytes[16]): Stat ID made up of three 32-bit words.

## Returns

- `success` (boolean): True if the stat was read.
- `value` (int64): 64-bit value or zero on failure.

## Notes

Client only.
