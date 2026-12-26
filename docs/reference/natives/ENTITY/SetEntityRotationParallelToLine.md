---
name: SetEntityRotationParallelToLine
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityRotationParallelToLine

Aligns an entity parallel to the line between two points.

```lua
SetEntityRotationParallelToLine(entity: Entity, startPoint: vector3, endPoint: vector3, alignmentOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `startPoint` (vector3): World coordinates of the start of the segment, in metres.
- `endPoint` (vector3): World coordinates of the end of the segment, in metres.
- `alignmentOption` (boolean): Additional orientation switch. The effect of changing it is not confirmed yet. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a car lined up with a road that goes from one point to the other
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then
    SetEntityRotationParallelToLine(car, vector3(-2031.6, -5680.0, 3.0), vector3(-2011.6, -5680.0, 3.0))
end
```
