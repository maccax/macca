---
name: ResetAssistedMovementRouteWeights
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ResetAssistedMovementRouteWeights

Resets both assisted route weights to 0.5 each.

```lua
ResetAssistedMovementRouteWeights(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetAssistedMovementRouteWeights()
```
