---
name: ReleasePerscharPositionSelector
kind: native
category: PERSCHAR
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- perschar: persistent character handle
ReleasePerscharPositionSelector(perschar)
```
