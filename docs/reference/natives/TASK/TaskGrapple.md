---
name: TaskGrapple
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskGrapple

Submits a grappling task and returns the constant 1.

```lua
TaskGrapple(grappleData: record reference): integer
```

## Parameters

- `grappleData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

The integer 1, including when no task was installed.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- TaskGrapple requires a typed binding for reference arguments.
```
