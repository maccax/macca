---
name: Unnamed_13725
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_13725

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests one of four bits in the resolved record. Indices outside 0 through 3 always return false.

```lua
Unnamed_13725(reference: bytes[16], flagIndex: uint32): boolean
```

## Parameters

- `reference` (bytes[16]): Inline 16-byte record. How it is laid out inside is not known yet.
- `flagIndex` (uint32): Bit index from 0 through 3. An index of 4 or more returns false. Seen in the game: 0.

## Returns

Boolean result of the test.

Nobody knows its real name yet: `Unnamed_13725` is a placeholder. An idea? Open an issue.
