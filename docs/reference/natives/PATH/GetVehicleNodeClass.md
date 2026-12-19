---
name: GetVehicleNodeClass
kind: native
category: PATH
status: experimental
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

Experimental client call.
