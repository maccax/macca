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
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is not confirmed yet for this command. Seen in the game: 0.5, 0.25.
- `center` (vector3): Likely center of the circle. The three coordinates are checked separately.
- `orbitSetting` (number): Orbit setting. Zero and -1 were observed. Its role as a radius is not confirmed yet.
- `flightTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskFlyingCircle(PlayerPedId(), 0.5, GetEntityCoords(PlayerPedId()), 1.0, 1.0)
```
