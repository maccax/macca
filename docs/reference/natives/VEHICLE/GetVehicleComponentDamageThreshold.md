---
name: GetVehicleComponentDamageThreshold
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleComponentDamageThreshold

Returns the part damage threshold, or zero if the part cannot be found.

```lua
GetVehicleComponentDamageThreshold(vehicle: Vehicle, componentKey: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.

## Returns

The part's damage threshold, or 0 if the part cannot be found.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleComponentDamageThreshold(GetVehiclePedIsUsing(PlayerPedId()), componentKey))
```
