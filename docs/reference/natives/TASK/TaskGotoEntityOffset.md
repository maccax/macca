---
name: TaskGotoEntityOffset
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGotoEntityOffset

Moves to a position defined by a distance and angle around an entity.

```lua
TaskGotoEntityOffset(ped: Ped, target: Entity, duration: integer, targetRadius: number, angle: number, moveBlendRatio: number, flags: uint32): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `target` (Entity): Live target entity.
- `duration` (integer): Positive duration or -1 for special handling. Unit not confirmed yet.
- `targetRadius` (number): Requested distance from the target.
- `angle` (number): Angle in degrees from -180 to 180.
- `moveBlendRatio` (number): Requested movement blend ratio.
- `flags` (uint32): Movement flags. Start with zero.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: the ped walks up to three metres from the player and stops. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- 'ped' walks to a place three metres from the player
local function comeNear(ped)
    TaskGotoEntityOffset(ped, PlayerPedId(), -1, 3.0, 0.0, 1.0, 0)
end
```
