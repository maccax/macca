---
name: IsInteriorEntitySetValid
kind: native
category: INTERIOR
status: experimental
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

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
