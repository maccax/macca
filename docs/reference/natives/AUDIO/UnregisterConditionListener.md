---
name: UnregisterConditionListener
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# UnregisterConditionListener

Removes the current context's condition listener by reference.

```lua
UnregisterConditionListener(listener: int64): void
```

## Parameters

- `listener` (int64): Managed callback reference owned by the current context.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- listener: managed callback reference owned by the current context
UnregisterConditionListener(listener)
```
