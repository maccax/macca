---
name: IsVehicleNodeIdValid
kind: native
category: PATH
status: experimental
confidence: verified
---

# IsVehicleNodeIdValid

Tests the node identifier’s low 16 bits. The value with all 16 bits set is invalid.

```lua
IsVehicleNodeIdValid(nodeId: integer): boolean
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup. Observed examples include 0, 1.

## Returns

Tests the node identifier’s low 16 bits. The value with all 16 bits set is invalid.

## Notes

Client only.
