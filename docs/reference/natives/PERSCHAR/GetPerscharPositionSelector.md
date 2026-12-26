---
name: GetPerscharPositionSelector
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharPositionSelector

Reads the persistent character's current position selector. Zero if the context is unavailable.

```lua
GetPerscharPositionSelector(perschar: Entity): integer
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

The persistent character's current position selector, or 0 if the context is unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- perschar: one of the persistent characters of the game
print(GetPerscharPositionSelector(perschar))
```
