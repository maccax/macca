---
name: HoldPerscharPositionSelector
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# HoldPerscharPositionSelector

Requests retention of the persistent character's current selector when a position source exists.

```lua
HoldPerscharPositionSelector(perschar: Entity): void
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
HoldPerscharPositionSelector(perschar)
```
