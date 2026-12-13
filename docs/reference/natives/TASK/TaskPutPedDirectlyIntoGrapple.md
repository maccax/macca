---
name: TaskPutPedDirectlyIntoGrapple
kind: native
category: TASK
status: experimental
confidence: guess
---

# TaskPutPedDirectlyIntoGrapple

Places the actors directly into the supplied grapple task.

```lua
TaskPutPedDirectlyIntoGrapple(grappleData: record reference): void
```

## Parameters

- `grappleData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- TaskPutPedDirectlyIntoGrapple requires a typed binding for reference arguments.
```
