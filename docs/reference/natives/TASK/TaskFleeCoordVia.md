---
name: TaskFleeCoordVia
kind: native
category: TASK
status: stable
confidence: probable
---

# TaskFleeCoordVia

Directs the ped to flee a position via a second point.

```lua
TaskFleeCoordVia(ped: Ped, position: vector3, viaPosition: vector3, fleeMode: integer, fleeFlags: int64 = 0): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `viaPosition` (vector3): Intermediate world position on the escape route.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are unconfirmed. Observed values include 0, 17.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Observed values include 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'ped' runs away from a danger, through a second place
local function flee(ped, danger, way)
    TaskFleeCoordVia(ped, danger, way, 0)
end
```
