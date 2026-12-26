---
name: HasVehicleLightGroup
kind: native
category: VEHICLE
status: stable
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

True if the vehicle defines the requested light group.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasVehicleLightGroup(GetVehiclePedIsUsing(PlayerPedId()), lightGroup))
```
