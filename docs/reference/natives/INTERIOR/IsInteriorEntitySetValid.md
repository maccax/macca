---
name: IsInteriorEntitySetValid
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# IsInteriorEntitySetValid

Checks whether the entity set is defined in the specified interior.

```lua
IsInteriorEntitySetValid(interior: integer, setHash: Hash): boolean
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.
- `setHash` (Hash): Name key of an entity set defined for this interior.

## Returns

True if the entity set is defined in the specified interior, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
print(IsInteriorEntitySetValid(interior, setHash))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
