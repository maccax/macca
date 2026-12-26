---
name: TaskVehicleShootAtPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskVehicleShootAtPed

Tells a vehicle occupant to shoot at a ped.

```lua
TaskVehicleShootAtPed(ped: Ped, targetPed: Ped, firingTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `firingTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'gunner', in a vehicle, shoots at the player
local function shootAtMe(gunner)
    TaskVehicleShootAtPed(gunner, PlayerPedId(), 1.0)
end
```
