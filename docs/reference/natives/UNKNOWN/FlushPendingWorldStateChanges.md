---
name: FlushPendingWorldStateChanges
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
FlushPendingWorldStateChanges()
```
