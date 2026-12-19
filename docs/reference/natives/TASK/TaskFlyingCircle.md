---
name: TaskFlyingCircle
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskFlyingCircle

Assigns a circling flight task.

```lua
TaskFlyingCircle(ped: Ped, speed: number, center: vector3, orbitSetting: number, flightTuning: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command. Observed values include 0.5, 0.25.
- `center` (vector3): Likely center of the circle. The three coordinates are checked separately.
- `orbitSetting` (number): Orbit setting. Zero and -1 were observed. Its role as a radius is unconfirmed.
- `flightTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskFlyingCircle(PlayerPedId(), 1.0, GetEntityCoords(PlayerPedId()), 1.0, 1.0)
```
