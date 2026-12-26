---
name: AddAudioGroupSlotEntry
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# AddAudioGroupSlotEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a reference to an audio group member's list if the slot is available.

```lua
AddAudioGroupSlotEntry(audioGroup: bytes[16], entry: int64, slot: uint32): void
```

## Parameters

- `audioGroup` (bytes[16]): Live 16-byte audio group handle.
- `entry` (int64): Managed reference to the entry to add.
- `slot` (uint32): Index of the member in the group, from 0 to 3, below the number of members.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- audioGroup: live 16-byte audio group handle
-- entry: managed reference to the entry to add
-- slot: group index from 0 to 3 and below the current count
AddAudioGroupSlotEntry(audioGroup, entry, slot)
```
