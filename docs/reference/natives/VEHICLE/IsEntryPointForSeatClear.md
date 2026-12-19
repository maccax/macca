---
name: IsEntryPointForSeatClear
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsEntryPointForSeatClear

Checks whether the ped's entry point for a vehicle seat is clear.

```lua
IsEntryPointForSeatClear(ped: Ped, vehicle: Vehicle, seatIndex: integer, checkSide: boolean, onEnter: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Observed values include -1.
- `checkSide` (boolean): Side check option. Its exact effect is unconfirmed.
- `onEnter` (boolean): Likely selects the entry check.

## Returns

true if the ped's entry point for a vehicle seat is clear, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntryPointForSeatClear(PlayerPedId(), GetVehiclePedIsUsing(PlayerPedId()), 0, true, true))
```
