---
name: IsEntityFragmentDetached
kind: native
category: FIRE
status: experimental
confidence: strong
---

# IsEntityFragmentDetached

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the physical fragment mapped to an entity link is already detached.

```lua
IsEntityFragmentDetached(entity: Entity, fragmentIndex: integer): boolean
```

## Parameters

- `entity` (Entity): Handle of an existing entity.
- `fragmentIndex` (integer): Physics link index to resolve to a fragment.

## Returns

Checks whether the physical fragment mapped to an entity link is already detached.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsEntityFragmentDetached(entity, fragmentIndex)
```
