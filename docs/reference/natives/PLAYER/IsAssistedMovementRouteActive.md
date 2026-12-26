---
name: IsAssistedMovementRouteActive
kind: native
category: PLAYER
status: stable
confidence: verified
---

# IsAssistedMovementRouteActive

Checks whether the local player has an active assisted route with points.

```lua
IsAssistedMovementRouteActive(): boolean
```

## Returns

True if the local player has an active assisted route containing points.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAssistedMovementRouteActive())
```
