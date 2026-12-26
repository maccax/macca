---
name: UnregisterConditionListener
kind: native
category: AUDIO
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnregisterConditionListener(0)
```
