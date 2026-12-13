---
name: GetVehicleNodePosition
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetVehicleNodePosition

Writes the vehicle navigation node's world position to the destination vector.

```lua
GetVehicleNodePosition(nodeId: integer, positionOut: out vector3): void
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.

## Returns

No direct return value.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
