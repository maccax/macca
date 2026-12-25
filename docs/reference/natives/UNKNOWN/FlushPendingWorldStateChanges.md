---
name: FlushPendingWorldStateChanges
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# FlushPendingWorldStateChanges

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
