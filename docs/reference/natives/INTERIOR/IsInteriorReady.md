---
name: IsInteriorReady
kind: native
category: INTERIOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsInteriorReady(0))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
