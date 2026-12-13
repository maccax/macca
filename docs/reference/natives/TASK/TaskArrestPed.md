---
name: TaskArrestPed
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskArrestPed

Tells the ped to arrest another character.

```lua
TaskArrestPed(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `targetPed` (Ped): Other character serving as the target.

## Returns

No return value.

## Notes

Client only.
