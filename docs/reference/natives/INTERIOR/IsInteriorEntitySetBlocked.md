---
name: IsInteriorEntitySetBlocked
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# IsInteriorEntitySetBlocked

Checks whether activation of this entity set is blocked in the interior.

```lua
IsInteriorEntitySetBlocked(interiorId: integer, setKey: Hash): boolean
```

## Parameters

- `interiorId` (integer): Valid handle of a currently loaded interior.
- `setKey` (Hash): Key of the entity set to check for an activation block.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
print(IsInteriorEntitySetBlocked(interior, setKey))
```

See also: IsValidInterior, DeactivateInteriorEntitySet
