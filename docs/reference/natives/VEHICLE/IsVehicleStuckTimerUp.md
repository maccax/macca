---
name: IsVehicleStuckTimerUp
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# IsVehicleStuckTimerUp

Checks whether the selected stuck timer has reached the specified time.

```lua
IsVehicleStuckTimerUp(vehicle: Vehicle, timerIndex: integer, durationMs: integer): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `timerIndex` (integer): Selector for the vehicle's stuck timer. Observed values include 0, 1, 2, 3.
- `durationMs` (integer): Elapsed-time threshold in milliseconds, capped at 65535. Observed values include 5000, 15000, 1000.

## Returns

true if the selected stuck timer has reached the specified time, otherwise false.

## Notes

Client only. Timer indices 0 through 3 occur in queries. The comparison time is capped at 65535 milliseconds.
