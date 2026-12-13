---
name: Unnamed_15007
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_15007

Looks up a record by its 32-bit key. On success it copies the six low flag bits into the caller's byte and preserves the two high bits. On failure it clears the byte.

```lua
Unnamed_15007(recordKey: uint32, flags: inout<byte>): boolean
```

## Parameters

- `recordKey` (uint32): Lookup key, matched on all 32 bits.
- `flags` (inout<byte>): Writable byte. Its upper two bits are inputs on success.

## Returns

True if the key was found.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_15007` is a placeholder. An idea? Open an issue.
