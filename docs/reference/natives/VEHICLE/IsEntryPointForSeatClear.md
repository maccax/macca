---
name: IsEntryPointForSeatClear
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# IsEntryPointForSeatClear

Checks whether the ped's entry point for a vehicle seat is clear.

```lua
IsEntryPointForSeatClear(ped: Ped, vehicle: Vehicle, seatIndex: integer, checkSide: boolean, sideOption: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `seatIndex` (integer): Seat relative to the driver. -1 selects the driver and 0 the first passenger. Available seats depend on the model. Observed values include -1.
- `checkSide` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `sideOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

true if the ped's entry point for a vehicle seat is clear, otherwise false.

## Notes

Client only.
