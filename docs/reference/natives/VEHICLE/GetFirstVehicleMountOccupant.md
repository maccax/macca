---
name: GetFirstVehicleMountOccupant
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetFirstVehicleMountOccupant

Returns the first mounted entity found on the vehicle or an empty handle.

```lua
GetFirstVehicleMountOccupant(carrier: Entity): Entity
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

Returns the first mounted entity found on the vehicle or an empty handle.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetFirstVehicleMountOccupant(PlayerPedId()))
```
