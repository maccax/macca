---
name: UnregisterConditionGroupListener
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# UnregisterConditionGroupListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes the current context's group listener by reference.

```lua
UnregisterConditionGroupListener(listener: int64): void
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
UnregisterConditionGroupListener(listener)
```
