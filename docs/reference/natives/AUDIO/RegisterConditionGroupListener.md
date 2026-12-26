---
name: RegisterConditionGroupListener
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# RegisterConditionGroupListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers a listener for changes to a condition group result.

```lua
RegisterConditionGroupListener(listener: int64, groupKey: uint32): void
```

## Parameters

- `listener` (int64): Managed callback reference owned by the current context.
- `groupKey` (uint32): Condition group key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- listener: managed callback reference owned by the current context
-- groupKey: condition group key
RegisterConditionGroupListener(listener, groupKey)
```
