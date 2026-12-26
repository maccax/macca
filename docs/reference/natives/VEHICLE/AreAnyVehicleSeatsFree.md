---
name: AreAnyVehicleSeatsFree
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# AreAnyVehicleSeatsFree

Checks whether the vehicle has any available seats.

```lua
AreAnyVehicleSeatsFree(vehicle: Vehicle, seatOption: boolean = false): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatOption` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

true if the vehicle has any available seats, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AreAnyVehicleSeatsFree(GetVehiclePedIsUsing(PlayerPedId()), true))
```
