---
name: IsInteriorReady
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# IsInteriorReady

Checks whether the specified interior is ready for use.

```lua
IsInteriorReady(interior: integer): boolean
```

## Parameters

- `interior` (integer): Identifier returned by an interior lookup.

## Returns

True if the specified interior is ready for use, otherwise false.

## Notes

Client only.

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
