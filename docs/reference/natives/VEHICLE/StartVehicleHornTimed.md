---
name: StartVehicleHornTimed
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# StartVehicleHornTimed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- durationMs: duration in milliseconds, -1 selects an extremely long duration
StartVehicleHornTimed(GetVehiclePedIsUsing(PlayerPedId()), durationMs)
```
