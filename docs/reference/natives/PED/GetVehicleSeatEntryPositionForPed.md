---
name: GetVehicleSeatEntryPositionForPed
kind: native
category: PED
status: stable
confidence: verified
---

# GetVehicleSeatEntryPositionForPed

Computes the position for the ped to enter a vehicle seat.

```lua
GetVehicleSeatEntryPositionForPed(ped: Ped, vehicle: Vehicle, seatIndex: integer): vector3
```

## Parameters

- `ped` (Ped): Ped whose component is accessed.
- `vehicle` (Vehicle): Vehicle containing the seat.
- `seatIndex` (integer): Seat index, minus one for the driver.

## Returns

The return representation is not known yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleSeatEntryPositionForPed(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), 0))
```
