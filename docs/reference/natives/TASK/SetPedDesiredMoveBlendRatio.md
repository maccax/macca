---
name: SetPedDesiredMoveBlendRatio
kind: native
category: TASK
status: experimental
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

Client only.
