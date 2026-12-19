---
name: SetVehicleHasBeenOwnedByPlayer
kind: native
category: VEHICLE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleHasBeenOwnedByPlayer(GetVehiclePedIsUsing(PlayerPedId()), true)
```
