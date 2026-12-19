---
name: SetPedDesiredMoveBlendRatio
kind: native
category: TASK
status: stable
confidence: strong
---

# SetPedDesiredMoveBlendRatio

Changes the ped's desired movement blend ratio.

```lua
SetPedDesiredMoveBlendRatio(ped: Ped, moveBlendRatio: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `moveBlendRatio` (number): Unitless locomotion blend value used to choose or request a gait. Observed values include 3, 1.0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDesiredMoveBlendRatio(PlayerPedId(), 1.0)
```
