---
name: ReleasePerscharPositionSelector
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ReleasePerscharPositionSelector

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
