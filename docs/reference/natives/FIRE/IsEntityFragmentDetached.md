---
name: IsEntityFragmentDetached
kind: native
category: FIRE
status: stable
confidence: strong
---

# IsEntityFragmentDetached

Checks whether the physical fragment mapped to an entity link is already detached.

```lua
IsEntityFragmentDetached(entity: Entity, fragmentIndex: integer): boolean
```

## Parameters

- `entity` (Entity): Handle of an existing entity.
- `fragmentIndex` (integer): Physics link index to resolve to a fragment.

## Returns

True if the physical fragment associated with the entity link is already detached.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityFragmentDetached(PlayerPedId(), 0))
```
