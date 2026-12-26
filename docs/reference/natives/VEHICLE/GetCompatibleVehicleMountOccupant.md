---
name: GetCompatibleVehicleMountOccupant
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetCompatibleVehicleMountOccupant

Returns the mount occupant for a compatible model, otherwise an empty reference.

```lua
GetCompatibleVehicleMountOccupant(vehicle: Vehicle): Entity
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

The mount occupant for a compatible model, or an empty reference otherwise.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCompatibleVehicleMountOccupant(GetVehiclePedIsUsing(PlayerPedId())))
```
