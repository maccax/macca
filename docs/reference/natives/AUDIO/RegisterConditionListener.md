---
name: RegisterConditionListener
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RegisterConditionListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers a listener for individual condition changes in the current context.

```lua
RegisterConditionListener(listener: int64, key: uint32): void
```

## Parameters

- `listener` (int64): Managed callback reference owned by the current context.
- `key` (uint32): Registration key for individual tracking.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- listener: managed callback reference owned by the current context
-- key: registration key for individual tracking
RegisterConditionListener(listener, key)
```
