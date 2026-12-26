---
name: GetPedItemInteractionTargetCoords
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetPedItemInteractionTargetCoords

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Computes the target point of an item interaction. On an extended target the point can move with the ped. Writes only on success.

```lua
GetPedItemInteractionTargetCoords(ped: Ped, alternatePoint: boolean): (boolean, vector3)
```

## Parameters

- `ped` (Ped): Current ped handle.
- `alternatePoint` (boolean): False selects the first point definition and true selects the second.

## Returns

- `result` (boolean): Computes the target point of an item interaction. On an extended target the point can move with the ped. Writes only on success.
- `interactionPointOut` (vector3): Position on success. Reserve sixteen bytes aligned to sixteen.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetPedItemInteractionTargetCoords(ped, alternatePoint)
```
