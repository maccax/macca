---
name: TryGetGroupDisplayFlags
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# TryGetGroupDisplayFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a record by its 32-bit key. On success it copies the six low flag bits into the caller's byte and preserves the two high bits. On failure it clears the byte.

```lua
TryGetGroupDisplayFlags(recordKey: uint32, flags: bytes[8]): (boolean, bytes[8])
```

## Parameters

- `recordKey` (uint32): Key of the group record to look up.
- `flags` (bytes[8]): Writable byte. Its upper two bits are inputs on success.

## Returns

- `result` (boolean): Not described yet.
- `flags` (bytes[8]): Not described yet.

## Notes

Client only.
