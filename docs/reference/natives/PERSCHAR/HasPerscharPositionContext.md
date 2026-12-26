---
name: HasPerscharPositionContext
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# HasPerscharPositionContext

Checks whether the persistent character's position context is available.

```lua
HasPerscharPositionContext(perschar: Entity): boolean
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

True if the persistent character's position context is available.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- perschar: one of the persistent characters of the game
print(HasPerscharPositionContext(perschar))
```
