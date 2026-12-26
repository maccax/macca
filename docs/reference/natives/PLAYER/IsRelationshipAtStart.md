---
name: IsRelationshipAtStart
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsRelationshipAtStart

Checks whether the relationship is in its initial state.

```lua
IsRelationshipAtStart(): boolean
```

## Returns

True if the relationship is still in its initial state.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsRelationshipAtStart())
```
