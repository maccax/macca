---
name: GetNthClosestVehicleNodeFavourDirection
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetNthClosestVehicleNodeFavourDirection

Searches nearby nodes in a preferred direction and writes the selected node data.

```lua
GetNthClosestVehicleNodeFavourDirection(position: vector3, directionPoint: vector3, rank: integer, positionOut: out vector3, headingOut: out number, searchContext: unknown64, nodeFlags: integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `directionPoint` (vector3): World point favoring the direction of the node search.
- `rank` (integer): Rank of the candidate node in the proximity search. Observed examples include 0.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `headingOut` (out number): Writable orientation associated with the selected road location. The angular unit is unconfirmed.
- `searchContext` (unknown64): Auxiliary navigation search argument. Zero selects the ordinary branch. Its nonzero representation is unresolved.
- `nodeFlags` (integer): Bit mask selecting navigation options. The complete bit assignments are unconfirmed. Observed examples include 1.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
