---
name: TaskFlyingCircle
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskFlyingCircle

Assigns a circling flight task.

```lua
TaskFlyingCircle(ped: Ped, speed: number, circleData: bytes[16], radius: number, flightTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command. Observed values include 0.5, 0.25.
- `circleData` (bytes[16]): Inline 16-byte record. Field meanings and initialisation requirements are only partly known.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 0, -1.
- `flightTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only. Record contents need confirmation before use.

## Example

```lua
-- TaskFlyingCircle requires a verified, initialised record.
```
