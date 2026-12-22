---
name: ResetAssistedMovementRouteScale
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetAssistedMovementRouteScale

Resets the local player's single assisted route scale to zero.

```lua
ResetAssistedMovementRouteScale(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetAssistedMovementRouteScale()
```
