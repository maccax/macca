---
name: GetPedPopulationBudgetScaleOverride
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPedPopulationBudgetScaleOverride

Reads the override for the character population budget. One means the normal calculation is used.

```lua
GetPedPopulationBudgetScaleOverride(): number
```

## Returns

Reads the override for the character population budget. One means the normal calculation is used.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedPopulationBudgetScaleOverride())
```
