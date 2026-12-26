---
name: LockRelationshipProgression
kind: native
category: PLAYER
status: stable
confidence: strong
---

# LockRelationshipProgression

Locks changes to the relationship level and state without resetting points.

```lua
LockRelationshipProgression(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
LockRelationshipProgression()
```
