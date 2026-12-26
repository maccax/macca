---
name: GetVehicleComponentDamageRatio
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleComponentDamageRatio

Returns damage as a fraction of the part threshold, clamped to 0-1. An unknown part returns 0.

```lua
GetVehicleComponentDamageRatio(vehicle: Vehicle, componentKey: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.

## Returns

Damage divided by the part's threshold and clamped to 0-1, or 0 for an unknown part.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleComponentDamageRatio(GetVehiclePedIsUsing(PlayerPedId()), componentKey))
```
