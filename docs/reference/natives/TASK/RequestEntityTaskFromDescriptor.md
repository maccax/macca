---
name: RequestEntityTaskFromDescriptor
kind: native
category: TASK
status: experimental
confidence: strong
---

# RequestEntityTaskFromDescriptor

Uses the descriptor to prepare a task for the entity, updates the task flags and reports whether the request was accepted.

```lua
RequestEntityTaskFromDescriptor(entity: Entity, descriptor: bytes[88]): boolean
```

## Parameters

- `entity` (Entity): Entity receiving the task.
- `descriptor` (bytes[88]): Initialized task descriptor, observed reads cover up to eighty-four bytes.

## Returns

Boolean result of the test.

## Notes

Client only.
