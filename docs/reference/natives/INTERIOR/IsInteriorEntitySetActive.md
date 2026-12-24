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

Client only. Tried in the game on 24/12/2026. It says what was asked for: true for an unknown name too, once activated.

## Example

```lua
-- is this flat being painted?
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
print(IsInteriorEntitySetActive(interior, 0xA5C5366C))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, GetInteriorFromCollision
