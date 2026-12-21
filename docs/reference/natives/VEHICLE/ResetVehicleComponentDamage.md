---
name: ResetVehicleComponentDamage
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ResetVehicleComponentDamage

Requests a damage reset for one part.

```lua
ResetVehicleComponentDamage(vehicle: Vehicle, componentKey: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetVehicleComponentDamage(GetVehiclePedIsUsing(PlayerPedId()), componentKey)
```
