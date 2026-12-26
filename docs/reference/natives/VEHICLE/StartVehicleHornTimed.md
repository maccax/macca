---
name: StartVehicleHornTimed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# StartVehicleHornTimed

Requests a continuous vehicle horn blast for the given duration in milliseconds.

```lua
StartVehicleHornTimed(vehicle: Vehicle, durationMs: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `durationMs` (integer): Duration in milliseconds, -1 selects an extremely long duration.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StartVehicleHornTimed(GetVehiclePedIsUsing(PlayerPedId()), 0)
```
