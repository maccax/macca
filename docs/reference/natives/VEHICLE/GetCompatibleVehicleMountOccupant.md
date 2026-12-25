---
name: GetCompatibleVehicleMountOccupant
kind: native
category: VEHICLE
status: experimental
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

Returns the mount occupant for a compatible model, otherwise an empty reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetCompatibleVehicleMountOccupant(GetVehiclePedIsUsing(PlayerPedId())))
```
