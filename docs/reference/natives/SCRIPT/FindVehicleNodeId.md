---
name: FindVehicleNodeId
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# FindVehicleNodeId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
