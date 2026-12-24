---
name: GetVehicleNodeClass
kind: native
category: PATH
status: stable
confidence: strong
---

# GetVehicleNodeClass

Reads the class of a road node. The meaning of each class is unconfirmed.

```lua
GetVehicleNodeClass(nodeId: integer): (boolean, uint32)
```

## Parameters

- `nodeId` (integer): Valid vehicle node ID.

## Returns

- `found` (boolean): True when the game found it.
- `nodeClass` (uint32): The class of the node, whose meaning is unconfirmed.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, nodeClass = GetVehicleNodeClass(0)
print(found, nodeClass)
```
