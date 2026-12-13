---
name: GetRandomVehicleNode
kind: native
category: PATH
status: experimental
confidence: guess
---

# GetRandomVehicleNode

Searches for a random vehicle node within the radius and writes its position and ID.

```lua
GetRandomVehicleNode(position: vector3, radius: number, filter: boolean, positionOut: out vector3, nodeOut: out integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `filter` (boolean): Boolean node-selection filter. Its class mapping is unconfirmed. Observed examples include false.
- `positionOut` (out vector3): Writable destination for a world-space position. Read it after a successful lookup.
- `nodeOut` (out integer): Writable destination for the selected node ID.

## Returns

True for a successful query. Consume the output fields only on success.

## Notes

Research signature only. This calling convention has no supported Lua binding.

## Example

```lua
-- No supported Lua call for this operation.
```
