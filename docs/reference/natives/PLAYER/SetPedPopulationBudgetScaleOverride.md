---
name: SetPedPopulationBudgetScaleOverride
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPedPopulationBudgetScaleOverride

Overrides the character population budget scale. Values from zero up to but excluding one replace the normal calculation. One restores it.

```lua
SetPedPopulationBudgetScaleOverride(budgetScale: number): void
```

## Parameters

- `budgetScale` (number): Scale from 0 through 1. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedPopulationBudgetScaleOverride(1.0)
```
