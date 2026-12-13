---
name: TaskCombatAnimalWarn
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskCombatAnimalWarn

Directs an animal to warn another ped.

```lua
TaskCombatAnimalWarn(ped: Ped, targetPed: Ped, mode: integer): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.
- `mode` (integer): Selector for this operation. The mapping from codes to behaviours is unconfirmed.

## Returns

No return value.

## Notes

Client only.
