---
name: IsValidInterior
kind: native
category: INTERIOR
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local interior = GetInteriorFromEntity(PlayerPedId())
if IsValidInterior(interior) then print('inside', interior) end
```

See also: GetInteriorFromEntity, GetInteriorAtCoords, IsInteriorEntitySetActive, GetInteriorFromCollision
