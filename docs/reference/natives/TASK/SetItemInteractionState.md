---
name: SetItemInteractionState
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetItemInteractionState

Changes the ped's item-interaction state.

```lua
SetItemInteractionState(ped: Ped, stateId: integer, blend: number = 0.25): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `stateId` (integer): Numeric item-interaction state.
- `blend` (number): Blend setting for the transition. The scale depends on the task. Observed values include 0.25.

## Returns

No return value.

## Notes

Client only.
