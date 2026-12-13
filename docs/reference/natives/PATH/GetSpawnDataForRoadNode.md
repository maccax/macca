---
name: GetSpawnDataForRoadNode
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetSpawnDataForRoadNode

Writes a spawn position and heading associated with a road node.

```lua
GetSpawnDataForRoadNode(nodeId: integer, referencePoint: vector3, positionOut: out vector3, headingOut: out number): void
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup.
- `referencePoint` (vector3): World-space location as x, y and z in world distance units.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `headingOut` (out number): Writable orientation associated with the selected road location. The angular unit is unconfirmed.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
