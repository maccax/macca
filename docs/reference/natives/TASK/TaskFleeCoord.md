---
name: TaskFleeCoord
kind: native
category: TASK
status: stable
confidence: probable
---

# TaskFleeCoord

Makes the ped flee from a world position.

```lua
TaskFleeCoord(ped: Ped, position: vector3, fleeMode: integer, fleeFlags: int64): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `position` (vector3): World position in x, y, z order.
- `fleeMode` (integer): Selector for the flee behaviour. Mode meanings are not confirmed yet. Seen in the game: 7, 1, 5, 8.
- `fleeFlags` (int64): 64-bit mask defining options for the flee task. Zero leaves all these bits clear. Seen in the game: 0, 65792.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskFleeCoord(PlayerPedId(), GetEntityCoords(PlayerPedId()), 7, 0)
```
