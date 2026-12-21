---
name: BringVehicleToHaltWithPed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# BringVehicleToHaltWithPed

Requests a controlled stop with a ped assigned to the maneuver.

```lua
BringVehicleToHaltWithPed(vehicle: Vehicle, ped: Ped, distance: number, durationMs: integer, controlVertical: boolean, haltOption: boolean, timing: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `ped` (Ped): Ped to use.
- `distance` (number): Requested stopping distance.
- `durationMs` (integer): Positive duration in milliseconds. The special value -1 is accepted.
- `controlVertical` (boolean): Likely controls vertical motion.
- `haltOption` (boolean): Unconfirmed braking option.
- `timing` (integer): Timing value no greater than duration. Unit unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BringVehicleToHaltWithPed(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), 1.0, 0, true, true, 0)
```
