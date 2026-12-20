---
name: IsVehicleDoorDamaged
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleDoorDamaged

Tells whether a door is broken.

```lua
IsVehicleDoorDamaged(vehicle: Vehicle, door: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `door` (integer): The index of the door, from 0.

## Returns

true when it is broken.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(IsVehicleDoorDamaged(vehicle, 0))
```

See also: IsVehicleDoorBroken
