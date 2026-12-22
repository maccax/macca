---
name: SetPlayerInteractiveFocusFromDescriptor
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerInteractiveFocusFromDescriptor

Updates the player's interaction target and settings from a descriptor.

```lua
SetPlayerInteractiveFocusFromDescriptor(player: uint32, focusTarget: Entity, focusData: bytes[40]): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `focusTarget` (Entity): Entity to focus on or an empty reference to clear the target.
- `focusData` (bytes[40]): Valid 40-byte descriptor. Two options are read at zero-based positions 32 and 34.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPlayerInteractiveFocusFromDescriptor(player, focusTarget, focusData)
```
