---
name: TaskVehicleShootAtCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleShootAtCoord

Tells a vehicle occupant to shoot towards a position.

```lua
TaskVehicleShootAtCoord(ped: Ped, aimPosition: vector3, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'gunner', in a vehicle, shoots at this place
local function shootAt(gunner, place)
    TaskVehicleShootAtCoord(gunner, place, 1.0)
end
```
