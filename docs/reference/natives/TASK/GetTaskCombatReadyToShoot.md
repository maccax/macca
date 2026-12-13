---
name: GetTaskCombatReadyToShoot
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetTaskCombatReadyToShoot

Checks whether the ped's combat task is ready to fire.

```lua
GetTaskCombatReadyToShoot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped's combat task is ready to fire, otherwise false.

## Notes

Client only.
