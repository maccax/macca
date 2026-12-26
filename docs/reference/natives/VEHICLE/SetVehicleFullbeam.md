---
name: SetVehicleFullbeam
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleFullbeam

Changes a vehicle lighting setting. Its effect on the high beams is not confirmed yet.

```lua
SetVehicleFullbeam(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only. The effect on high-beam range awaits confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleFullbeam(GetVehiclePedIsUsing(PlayerPedId()), true)
```

See also: SetVehicleHasUnbreakableLights, SetVehicleLights
