---
name: SetEnableVehicleSlipstreaming
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetEnableVehicleSlipstreaming

Turns slipstreaming on or off for every vehicle: one that follows another closely goes faster.

```lua
SetEnableVehicleSlipstreaming(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true turns it on, false off.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026 in races. Called without error; the gain in speed was not measured.

## Example

```lua
SetEnableVehicleSlipstreaming(true) -- for the race
-- at the end:
SetEnableVehicleSlipstreaming(false)
```

See also: TaskVehicleDriveToPoint2
