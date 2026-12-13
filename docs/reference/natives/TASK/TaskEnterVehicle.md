---
name: TaskEnterVehicle
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskEnterVehicle

Tells the ped to enter the vehicle at the requested seat.

```lua
TaskEnterVehicle(ped: Ped, vehicle: Vehicle, timeoutMs: integer, seatIndex: integer, moveBlendRatio: number, enterFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timeoutMs` (integer): Time allowed to complete the action, in milliseconds. Observed values include -1, 20000.
- `seatIndex` (integer): Seat relative to the driver. −1 selects the driver and 0 the first passenger. Available seats depend on the model.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait. Observed values include 1.5.
- `enterFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.

## Returns

No return value.

## Notes

Client only. The driver’s seat is −1. Seat 0 is the first passenger seat. A timeout of 20000 allows twenty seconds. Flags 1 and 17 are used for entry. An issued order does not guarantee that the ped reaches the seat.

See also: GetPedInVehicleSeat, GetScriptTaskStatus
