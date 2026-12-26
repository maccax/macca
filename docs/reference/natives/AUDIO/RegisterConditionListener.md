---
name: RegisterConditionListener
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RegisterConditionListener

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterConditionListener(0, 0)
```
