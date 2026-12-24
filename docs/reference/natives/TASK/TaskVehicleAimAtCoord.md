---
name: TaskVehicleAimAtCoord
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleAimAtCoord

Tells a vehicle occupant to aim at a world position.

```lua
TaskVehicleAimAtCoord(ped: Ped, aimPosition: vector3): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `aimPosition` (vector3): World position used for aiming.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'gunner', in a vehicle, aims at this place
local function aimAt(gunner, place)
    TaskVehicleAimAtCoord(gunner, place)
end
```
