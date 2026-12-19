---
name: FindVehicleNodeId
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# FindVehicleNodeId

Finds a road node using a search descriptor and returns its ID. Callers check for minus one.

```lua
FindVehicleNodeId(record: bytes[80]): integer
```

## Parameters

- `record` (bytes[80]): 16-byte aligned descriptor with a position, a floating-point value, masks and options spanning at least 80 bytes.

## Returns

integer value.

## Notes

Experimental client call.
