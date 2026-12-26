---
name: GetDirectVehicleMountOccupant
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# GetDirectVehicleMountOccupant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the vehicle found on the direct mount, or an empty reference.

```lua
GetDirectVehicleMountOccupant(vehicle: Vehicle): Entity
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Returns the vehicle found on the direct mount, or an empty reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetDirectVehicleMountOccupant(GetVehiclePedIsUsing(PlayerPedId())))
```
