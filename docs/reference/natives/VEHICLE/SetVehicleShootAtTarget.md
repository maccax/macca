---
name: SetVehicleShootAtTarget
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleShootAtTarget

Directs shooting from a vehicle towards a target.

```lua
SetVehicleShootAtTarget(ped: Ped, targetEntity: Entity, aimPosition: vector3, modeSwitch: boolean, firingOption: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetEntity` (Entity): Entity used as the target or reference for the action.
- `aimPosition` (vector3): World position used for aiming.
- `modeSwitch` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `firingOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
