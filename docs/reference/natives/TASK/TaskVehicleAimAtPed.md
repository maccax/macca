---
name: TaskVehicleAimAtPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleAimAtPed

Tells a vehicle occupant to aim at another ped.

```lua
TaskVehicleAimAtPed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'gunner', in a vehicle, aims at the player
local function aimAtMe(gunner)
    TaskVehicleAimAtPed(gunner, PlayerPedId())
end
```
