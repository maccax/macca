---
name: ClearCurrentThreadEventAssociations
kind: native
category: PED
status: experimental
confidence: strong
---

# ClearCurrentThreadEventAssociations

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
