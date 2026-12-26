---
name: ClearPlayerForcedAimPosition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ClearPlayerForcedAimPosition

Clears forced aiming at a point for the local player.

```lua
ClearPlayerForcedAimPosition(player: uint32, clearTarget: boolean): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `clearTarget` (boolean): Selects how the previous target is cleared. The effect on the transition is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the forced aim stops and the player lowers the weapon.

## Example

```lua
ClearPlayerForcedAimPosition(PlayerId(), true)
```
