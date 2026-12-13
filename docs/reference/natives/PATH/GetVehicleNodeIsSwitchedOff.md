---
name: GetVehicleNodeIsSwitchedOff
kind: native
category: PATH
status: experimental
confidence: strong
---

# GetVehicleNodeIsSwitchedOff

Returns false in the current version for every node identifier.

```lua
GetVehicleNodeIsSwitchedOff(nodeId: integer): boolean
```

## Parameters

- `nodeId` (integer): Node argument supplied by callers. The current implementation ignores its value.

## Returns

Always false in this release.

## Notes

Client only.
