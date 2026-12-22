---
name: SetPedPopulationBudgetScaleLimit
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPedPopulationBudgetScaleLimit

Limits the population budget scale used in automatic mode. A context-dependent minimum may still raise it.

```lua
SetPedPopulationBudgetScaleLimit(budgetScale: number): void
```

## Parameters

- `budgetScale` (number): Scale from 0 through 1. Out-of-range values are ignored.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedPopulationBudgetScaleLimit(1.0)
```
