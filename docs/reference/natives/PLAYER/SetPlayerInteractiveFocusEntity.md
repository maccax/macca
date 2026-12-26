---
name: SetPlayerInteractiveFocusEntity
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerInteractiveFocusEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets or clears the target entity for player interactions.

```lua
SetPlayerInteractiveFocusEntity(player: uint32, focusTarget: Entity, focusOptions: bytes[8]): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `focusTarget` (Entity): Entity to focus on or an empty reference to clear the target.
- `focusOptions` (bytes[8]): Two one-byte options. Their individual effects are unknown.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPlayerInteractiveFocusEntity(player, focusTarget, focusOptions)
```
