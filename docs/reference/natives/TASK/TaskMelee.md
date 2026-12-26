---
name: TaskMelee
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskMelee

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a melee task descriptor. The adapter returns 1 even when a task was not installed.

```lua
TaskMelee(meleeData: bytes[72]): integer
```

## Parameters

- `meleeData` (bytes[72]): Participants and close combat settings.

## Returns

The integer 1, including when no task was installed.

## Notes

Client only. The numeric result does not indicate whether the actor entered melee.
