---
name: TaskPutPedDirectlyIntoMelee
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskPutPedDirectlyIntoMelee

Places the actors directly into the supplied melee task.

```lua
TaskPutPedDirectlyIntoMelee(meleeData: record reference): void
```

## Parameters

- `meleeData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- TaskPutPedDirectlyIntoMelee requires a typed binding for reference arguments.
```
