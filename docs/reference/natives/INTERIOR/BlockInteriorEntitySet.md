---
name: BlockInteriorEntitySet
kind: native
category: INTERIOR
status: stable
confidence: verified
---

# BlockInteriorEntitySet

Blocks activation of the entity set in this interior and requests deactivation when first blocked.

```lua
BlockInteriorEntitySet(interiorId: integer, setKey: Hash): void
```

## Parameters

- `interiorId` (integer): Valid handle of a currently loaded interior.
- `setKey` (Hash): Key of the entity set to deactivate and block.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
BlockInteriorEntitySet(interior, setKey)
```

See also: IsInteriorEntitySetActive, DeactivateInteriorEntitySet
