---
name: TaskMoveToEntityWithDescriptor
kind: native
category: TASK
status: experimental
confidence: strong
---

# TaskMoveToEntityWithDescriptor

Submits a movement task with a target and a 48-byte descriptor containing flags and floating-point components.

```lua
TaskMoveToEntityWithDescriptor(ped: Ped, target: Entity, descriptor: bytes[48]): void
```

## Parameters

- `ped` (Ped): Ped receiving the task.
- `target` (Entity): Live entity reference.
- `descriptor` (bytes[48]): Inline 48-byte record. How it is laid out inside is not known yet.

## Returns

No return value.
