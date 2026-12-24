---
name: SetPlayerMaxMoveBlendRatio
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerMaxMoveBlendRatio

Sets the local player's upper movement blend limit and recalculates movement.

```lua
SetPlayerMaxMoveBlendRatio(player: uint32, moveBlendRatio: number): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `moveBlendRatio` (number): Requested movement blend ratio.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPlayerMaxMoveBlendRatio(PlayerId(), 1.0)
```
