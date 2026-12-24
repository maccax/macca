---
name: IsInteriorEntitySetActive
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# IsInteriorEntitySetActive

Checks whether the specified interior entity set is active.

```lua
IsInteriorEntitySetActive(interior: integer, setHash: Hash): boolean
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.

## Returns

True if the specified interior entity set is active, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
print(IsInteriorEntitySetActive(interior, setHash))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, GetInteriorFromCollision
