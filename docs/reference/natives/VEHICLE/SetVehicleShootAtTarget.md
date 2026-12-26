---
name: SetVehicleShootAtTarget
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleShootAtTarget

Directs shooting from a vehicle towards a target.

```lua
SetVehicleShootAtTarget(ped: Ped, targetEntity: Entity, aimPosition: vector3, modeSwitch: boolean, firingOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `aimPosition` (vector3): World position used for aiming.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `firingOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'gunner', in an armed vehicle, shoots at the player
local function shootAtMe(gunner)
    local me = PlayerPedId()
    SetVehicleShootAtTarget(gunner, me, GetEntityCoords(me), true)
end
```
