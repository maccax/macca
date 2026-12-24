---
name: IsVehicleNodeFlagSet
kind: native
category: TASK
status: stable
confidence: verified
---

# IsVehicleNodeFlagSet

Checks a flag on a road node. Returns false for an invalid node or index.

```lua
IsVehicleNodeFlagSet(nodeId: integer, nodeFlag: integer): boolean
```

## Parameters

- `nodeId` (integer): Road network node ID.
- `nodeFlag` (integer): Flag index from 0 through 24, not a mask.

## Returns

Checks a flag on a road node. Returns false for an invalid node or index.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local node = GetNthClosestVehicleNodeIdWithHeading(GetEntityCoords(PlayerPedId()), 1)
print(IsVehicleNodeFlagSet(node, 0))
```
