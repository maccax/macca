---
name: ReleasePerscharPositionSelector
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ReleasePerscharPositionSelector

Releases the request to hold the persistent character's position selector.

```lua
ReleasePerscharPositionSelector(perschar: Entity): void
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- perschar: one of the persistent characters of the game
ReleasePerscharPositionSelector(perschar)
```
