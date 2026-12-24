---
name: GetVehicleMountOccupant
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleMountOccupant

Returns the entity on the selected mount or an empty handle.

```lua
GetVehicleMountOccupant(carrier: Entity, mountIndex: integer): Entity
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.
- `mountIndex` (integer): Zero-based mount index. -1 searches for the first occupied one.

## Returns

Returns the entity on the selected mount or an empty handle.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
print(GetVehicleMountOccupant(car, 0))
```
