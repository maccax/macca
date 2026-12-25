---
name: HasVehicleLightGroup
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# HasVehicleLightGroup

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
