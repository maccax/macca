---
name: IsRelationshipProgressionLocked
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsRelationshipProgressionLocked

Checks whether the progression lock is set. A breakdown can also prevent changes.

```lua
IsRelationshipProgressionLocked(): boolean
```

## Returns

Checks whether the progression lock is set. A breakdown can also prevent changes.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsRelationshipProgressionLocked())
```
