---
name: ClearCurrentThreadEventAssociations
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearCurrentThreadEventAssociations

Clears entity associations with event points registered by the current thread.

```lua
ClearCurrentThreadEventAssociations(): void
```

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearCurrentThreadEventAssociations()
```
