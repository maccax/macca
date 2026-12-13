---
name: TaskMelee
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskMelee

Submits a melee task descriptor. The adapter returns 1 even when a task was not installed.

```lua
TaskMelee(meleeData: record reference): integer
```

## Parameters

- `meleeData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

The integer 1, including when no task was installed.

## Notes

Client only. No Lua binding for this reference layout. The numeric result does not indicate whether the actor entered melee.

## Example

```lua
-- TaskMelee requires a typed binding for reference arguments.
```
