---
name: IsInteriorEntitySetActive
kind: native
category: INTERIOR
status: experimental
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

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, GetInteriorFromCollision
