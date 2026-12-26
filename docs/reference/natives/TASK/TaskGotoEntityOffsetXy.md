---
name: TaskGotoEntityOffsetXy
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGotoEntityOffsetXy

Moves the ped to a point offset horizontally from the target.

```lua
TaskGotoEntityOffsetXy(ped: Ped, targetEntity: Entity, durationMs: integer, targetRadius: number, offsetX: number, offsetY: number, moveBlendRatio: number = 1.0, flags: uint32): void
```

## Parameters

- `ped` (Ped): Ped moving towards the target.
- `targetEntity` (Entity): Entity used as the offset origin.
- `durationMs` (integer): Requested duration, likely in milliseconds.
- `targetRadius` (number): Arrival radius around the target point.
- `offsetX` (number): Offset on the first horizontal axis.
- `offsetY` (number): Offset on the second horizontal axis.
- `moveBlendRatio` (number): Movement blend ratio. A value of 1 was observed.
- `flags` (uint32): Relative movement options. The individual bits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' walks to a place two metres to the right of the player
local function comeBeside(ped)
    TaskGotoEntityOffsetXy(ped, PlayerPedId(), -1, 0.5, 2.0, 0.0, 1.0, 0)
end
```
