---
name: HasVehicleAreaGroupAssignment
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# HasVehicleAreaGroupAssignment

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the vehicle has an assigned area group number. The group may no longer exist.

```lua
HasVehicleAreaGroupAssignment(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle in the world.

## Returns

Checks whether the vehicle has an assigned area group number. The group may no longer exist.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(HasVehicleAreaGroupAssignment(GetVehiclePedIsUsing(PlayerPedId())))
```
