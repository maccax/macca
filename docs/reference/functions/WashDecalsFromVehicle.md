---
name: WashDecalsFromVehicle
kind: function
category: VEHICLE
status: stable
confidence: strong
---

# WashDecalsFromVehicle

Removes the marks on a vehicle.

```lua
WashDecalsFromVehicle(vehicle: Vehicle, amount?: number): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `amount` (number): Read and ignored: everything goes.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
WashDecalsFromVehicle(vehicle, 1.0)
```

See also: SetVehicleDirtLevel
