---
name: TaskGrapple
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskGrapple

Submits a grappling task and returns the constant 1.

```lua
TaskGrapple(grappleData: bytes[72]): integer
```

## Parameters

- `grappleData` (bytes[72]): Participants and grappling settings.

## Returns

The integer 1, including when no task was installed.

## Notes

Client only.
