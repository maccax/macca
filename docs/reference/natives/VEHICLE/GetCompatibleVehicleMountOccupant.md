---
name: GetCompatibleVehicleMountOccupant
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetCompatibleVehicleMountOccupant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
