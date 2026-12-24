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

Client only. Tried in the game on 24/12/2026. The only one that tells a set that does not exist.

## Example

```lua
-- does this flat have that set?
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
print(IsInteriorEntitySetValid(interior, 0xA5C5366C))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
