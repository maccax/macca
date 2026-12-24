---
name: SetPlayerForcedAimAtPosition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerForcedAimAtPosition

Forces the local player to aim at a fixed world position.

```lua
SetPlayerForcedAimAtPosition(player: uint32, aimPoint: vector3, aimOptionA: boolean = false, aimOptionB: boolean = false): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `aimPoint` (vector3): World point to aim at.
- `aimOptionA` (boolean): First aiming option. Its effect needs testing.
- `aimOptionB` (boolean): Second aiming option. Its effect needs testing.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the player aims at the point asked for.

## Example

```lua
-- the player aims ten metres ahead
SetPlayerForcedAimAtPosition(PlayerId(), GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 10.0, 0.0)), true, true)
```
