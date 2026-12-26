---
name: IsAudioGroupSlotActive
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# IsAudioGroupSlotActive

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an audio group slot is active. Returns false out of range.

```lua
IsAudioGroupSlotActive(group: bytes[16], slot: uint32): boolean
```

## Parameters

- `group` (bytes[16]): Live 16-byte audio group handle.
- `slot` (uint32): Group index from 0 to 3 and below the current count.

## Returns

Checks whether an audio group slot is active. Returns false out of range.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- group: live 16-byte audio group handle
-- slot: group index from 0 to 3 and below the current count
print(IsAudioGroupSlotActive(group, slot))
```
