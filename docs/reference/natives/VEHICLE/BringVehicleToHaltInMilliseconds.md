---
name: BringVehicleToHaltInMilliseconds
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# BringVehicleToHaltInMilliseconds

Requests a controlled stop with a duration in milliseconds.

```lua
BringVehicleToHaltInMilliseconds(vehicle: Vehicle, distance: number, durationMs: integer, controlVertical: boolean, haltOption: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `distance` (number): Requested stopping distance.
- `durationMs` (integer): Positive duration in milliseconds. The special value -1 is accepted.
- `controlVertical` (boolean): Likely controls vertical motion.
- `haltOption` (boolean): Unconfirmed braking option.

## Returns

No return value.

## Notes

Client only. Checked in game on 21/12/2026: a moving car stops within the time asked for.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then BringVehicleToHaltInMilliseconds(car, 5.0, 3000, false) end
```
