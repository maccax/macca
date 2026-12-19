---
name: TaskItemInteractionFromDescriptor
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskItemInteractionFromDescriptor

Applies an interaction descriptor to a ped and reports whether the operation was accepted.

```lua
TaskItemInteractionFromDescriptor(ped: Ped, descriptor: bytes[96]): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `descriptor` (bytes[96]): Interaction block of at least 96 bytes with item settings and conditional references.

## Returns

Boolean.

## Notes

Experimental client call.
