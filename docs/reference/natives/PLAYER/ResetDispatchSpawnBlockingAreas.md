---
name: ResetDispatchSpawnBlockingAreas
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetDispatchSpawnBlockingAreas

Removes all areas that block dispatch spawns.

```lua
ResetDispatchSpawnBlockingAreas(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetDispatchSpawnBlockingAreas()
```
