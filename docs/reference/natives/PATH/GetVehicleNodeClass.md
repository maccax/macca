---
name: GetVehicleNodeClass
kind: native
category: PATH
status: stable
confidence: strong
---

# GetVehicleNodeClass

Reads a vehicle node classification code and reports success. The class meanings are unconfirmed.

```lua
GetVehicleNodeClass(nodeId: integer): (boolean, uint32)
```

## Parameters

- `nodeId` (integer): Valid vehicle node ID.

## Returns

- `result` (boolean): result
- `nodeClass` (uint32): nodeClass

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, nodeClass = GetVehicleNodeClass(0)
print(result, nodeClass)
```
