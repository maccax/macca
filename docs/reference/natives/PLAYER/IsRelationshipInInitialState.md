---
name: IsRelationshipInInitialState
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsRelationshipInInitialState

Checks for relationship state zero. Returns false if the manager is unavailable.

```lua
IsRelationshipInInitialState(): boolean
```

## Returns

Checks for relationship state zero. Returns false if the manager is unavailable.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsRelationshipInInitialState())
```
