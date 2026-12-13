---
name: SetVehicleHasBeenOwnedByPlayer
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetVehicleHasBeenOwnedByPlayer

Sets the marker that tracks whether a player has owned this vehicle.

```lua
SetVehicleHasBeenOwnedByPlayer(vehicle: Vehicle, owned: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `owned` (boolean): Marks the vehicle as previously owned. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
