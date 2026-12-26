---
name: HasVehicleLightGroup
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# HasVehicleLightGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the vehicle has a definition for the requested light group.

```lua
HasVehicleLightGroup(vehicle: Vehicle, lightGroup: Hash): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle in the world.
- `lightGroup` (Hash): Key of the requested light group.

## Returns

Checks whether the vehicle has a definition for the requested light group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lightGroup: key of the requested light group
print(HasVehicleLightGroup(GetVehiclePedIsUsing(PlayerPedId()), lightGroup))
```
