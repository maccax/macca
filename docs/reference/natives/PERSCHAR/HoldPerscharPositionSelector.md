---
name: HoldPerscharPositionSelector
kind: native
category: PERSCHAR
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- perschar: persistent character handle
HoldPerscharPositionSelector(perschar)
```
