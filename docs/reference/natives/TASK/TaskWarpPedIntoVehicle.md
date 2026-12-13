---
name: TaskWarpPedIntoVehicle
kind: native
category: TASK
status: stable
confidence: probable
---

# TaskWarpPedIntoVehicle

Assigns a task that places the ped in a vehicle seat.

```lua
TaskWarpPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: integer): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `seatIndex` (integer): −1 for the driver, −2 for an available seat, or a passenger index starting at 0.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function enterAsDriver(ped, vehicle)
    if GetPedInVehicleSeat(vehicle, -1) == 0 then TaskWarpPedIntoVehicle(ped, vehicle, -1) end
end
```

See also: GetVehicleAvailableSeatCount, GetVehiclePedIsUsing
