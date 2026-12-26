---
name: AddCoverPointWithReference
kind: native
category: MAP
status: stable
confidence: strong
---

# AddCoverPointWithReference

Creates a cover point with an optional reference and returns its ID.

```lua
AddCoverPointWithReference(coverId: integer, position: vector3, direction: number, usage: integer, height: integer, arc: integer, priority: boolean): integer
```

## Parameters

- `coverId` (integer): Reference cover point or minus one.
- `position` (vector3): World point to check.
- `direction` (number): Heading of the cover point, in degrees.
- `usage` (integer): Mode code to apply.
- `height` (integer): Height category from 0 to 2.
- `arc` (integer): Mode code to apply.
- `priority` (boolean): Option with an unknown effect.

## Returns

The ID of the new cover point.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local me = PlayerPedId()
print(AddCoverPointWithReference(-1, GetEntityCoords(me), GetEntityHeading(me), 0, 0, 0, false))
```
