---
name: GetStatValue64
kind: native
category: STATS
status: experimental
confidence: guess
---

# GetStatValue64

Reads eight bytes from a statistic selected by its descriptor. The boolean reports whether the read succeeded.

```lua
GetStatValue64(statDescriptor: input buffer, value: output buffer): boolean
```

## Parameters

- `statDescriptor` (input buffer): Readable statistic descriptor used to construct a 12-byte lookup record.
- `value` (output buffer): Writable output storage of 8 bytes.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.
