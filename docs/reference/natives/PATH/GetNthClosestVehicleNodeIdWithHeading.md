---
name: GetNthClosestVehicleNodeIdWithHeading
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetNthClosestVehicleNodeIdWithHeading

Returns the selected nearby node ID and writes its position and heading. Failure can give -1.

```lua
GetNthClosestVehicleNodeIdWithHeading(position: vector3, rank: integer, positionOut: out vector3, headingOut: out number, nodeFlags: integer): integer
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `rank` (integer): Rank of the candidate node in the proximity search.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `headingOut` (out number): Writable orientation associated with the selected road location. The angular unit is unconfirmed.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed.

## Returns

A vehicle node ID, or -1 when the search fails.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
