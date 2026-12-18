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
GetNthClosestVehicleNodeFavourDirection(position: vector3, direction: vector3, rank: integer, nodeOut: int64, headingOut: int64, optionsRef: int64, flags: uint32): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `direction` (vector3): Direction.
- `rank` (integer): Rank of the candidate node in the proximity search. Observed examples include 0.
- `nodeOut` (int64): Node out.
- `headingOut` (int64): Heading out.
- `optionsRef` (int64): Options ref.
- `flags` (uint32): Flags.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding. Signature revised on 18/12/2026 from the reverse study; the description may predate it.

## Example

```lua
-- No supported Lua call for this operation.
```
