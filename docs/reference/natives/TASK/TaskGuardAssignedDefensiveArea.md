---
name: TaskGuardAssignedDefensiveArea
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskGuardAssignedDefensiveArea

Assigns the ped to guard a designated defensive area.

```lua
TaskGuardAssignedDefensiveArea(ped: Ped, position: vector3, radius: number, guardTuning: number, durationMs: integer = -1): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `radius` (number): Radius of the relevant area in world distance units. Observed values include 0.
- `guardTuning` (number): Numeric tuning value for this action. Its unit and limits are unconfirmed. Observed values include 0, 5.
- `durationMs` (integer): Duration of the requested state or action, in milliseconds. Observed values include -1.

## Returns

No return value.

## Notes

Client only. The area can be specified by a world position. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskGuardAssignedDefensiveArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, 1.0)
```
