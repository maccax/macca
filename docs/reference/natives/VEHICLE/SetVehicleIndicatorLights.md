---
name: SetVehicleIndicatorLights
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleIndicatorLights

Changes one of a vehicle's two turn indicators.

```lua
SetVehicleIndicatorLights(vehicle: Vehicle, side: boolean, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `side` (boolean): Side selector. False and true address the two indicators separately. Their left/right order is not confirmed yet.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleIndicatorLights(GetVehiclePedIsUsing(PlayerPedId()), true, true)
```
