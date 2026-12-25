---
name: SubmitEntityTaskWithDefaults
kind: native
category: TASK
status: experimental
confidence: strong
---

# SubmitEntityTaskWithDefaults

Submits a copy of the task descriptor with default settings.

```lua
SubmitEntityTaskWithDefaults(entity: Entity, descriptor: bytes[96]): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `descriptor` (bytes[96]): Task descriptor initialized by the engine.

## Returns

Submits a copy of the task descriptor with default settings.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- descriptor: task descriptor initialized by the engine
print(SubmitEntityTaskWithDefaults(PlayerPedId(), descriptor))
```
