---
name: IsVehicleNodeIdValid
kind: native
category: PATH
status: stable
confidence: verified
---

# IsVehicleNodeIdValid

Tests the node identifier's low 16 bits. The value with all 16 bits set is invalid.

```lua
IsVehicleNodeIdValid(nodeId: integer): boolean
```

## Parameters

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup. Observed examples include 0, 1.

## Returns

Tests the node identifier's low 16 bits. The value with all 16 bits set is invalid.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleNodeIdValid(0))
```
