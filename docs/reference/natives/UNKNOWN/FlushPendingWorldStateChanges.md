---
name: FlushPendingWorldStateChanges
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# FlushPendingWorldStateChanges

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Processes the world state change queue without waiting for the usual deadlines.

```lua
FlushPendingWorldStateChanges(): void
```

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
FlushPendingWorldStateChanges()
```
