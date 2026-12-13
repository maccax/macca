---
name: IsValidInterior
kind: native
category: INTERIOR
status: experimental
confidence: verified
---

# IsValidInterior

Returns true for a positive interior number. This test alone does not establish that the interior is loaded.

```lua
IsValidInterior(interior: integer): boolean
```

## Parameters

- `interior` (integer): Signed interior number. Positive values pass this particular check.

## Returns

True if the supplied signed number is greater than zero.

## Notes

Client only.

See also: GetInteriorFromEntity, GetInteriorAtCoords, IsInteriorEntitySetActive, GetInteriorFromCollision
