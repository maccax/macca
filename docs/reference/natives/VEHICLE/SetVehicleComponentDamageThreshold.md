---
name: SetVehicleComponentDamageThreshold
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleComponentDamageThreshold

Overrides the part damage threshold without directly changing accumulated damage.

```lua
SetVehicleComponentDamageThreshold(vehicle: Vehicle, componentKey: Hash, threshold: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.
- `threshold` (number): Positive threshold. The model value removes the override.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleComponentDamageThreshold(GetVehiclePedIsUsing(PlayerPedId()), componentKey, 1.0)
```
