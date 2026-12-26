---
name: TaskWarpPedIntoVehicle
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskWarpPedIntoVehicle

Assigns a task that places the ped in a vehicle seat.

```lua
TaskWarpPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: integer): void
```

## Parameters

- `ped` (Ped): Existing ped to place in the vehicle. Check the result after the task.
- `vehicle` (Vehicle): Existing vehicle with usable seats.
- `seatIndex` (integer): -1 for the driver, when the seat is free; -2 for the first free seat; a passenger from 0. Nothing happens when the seat is taken or does not exist. Never below -2.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local function enterAsDriver(ped, vehicle)
    if GetPedInVehicleSeat(vehicle, -1) == 0 then TaskWarpPedIntoVehicle(ped, vehicle, -1) end
end
```

See also: GetVehicleAvailableSeatCount, GetVehiclePedIsUsing
