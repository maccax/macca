---
name: ClearAudioGroupSlot
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ClearAudioGroupSlot

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets one audio group slot without releasing the whole handle.

```lua
ClearAudioGroupSlot(group: bytes[16], slot: uint32): void
```

## Parameters

- `group` (bytes[16]): Live 16-byte audio group handle.
- `slot` (uint32): Group index from 0 to 3 and below the current count.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- group: live 16-byte audio group handle
-- slot: group index from 0 to 3 and below the current count
ClearAudioGroupSlot(group, slot)
```
