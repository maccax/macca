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

- `nodeId` (integer): Vehicle navigation node identifier returned by a node lookup. Seen in the game: 0, 1.

## Returns

True if at least one of the node ID's low 16 bits is zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVehicleNodeIdValid(0))
```
