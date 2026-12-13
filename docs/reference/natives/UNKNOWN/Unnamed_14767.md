---
name: Unnamed_14767
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_14767

Splits a packed record value into three unsigned byte values in low-to-high order. Each output occupies a separate integer.

```lua
Unnamed_14767(recordKey: uint32, lowByte: output buffer, middleByte: output buffer, highByte: output buffer): boolean
```

## Parameters

- `recordKey` (uint32): Key used to look up the record. Unsigned integer input. Its valid application range is unresolved.
- `lowByte` (output buffer): Writable output storage of 4 bytes.
- `middleByte` (output buffer): Writable output storage of 4 bytes.
- `highByte` (output buffer): Writable output storage of 4 bytes.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14767` is a placeholder. An idea? Open an issue.
