---
name: Unnamed_14859
kind: native
category: PATH
status: experimental
confidence: strong
---

# Unnamed_14859

Reads a vehicle node property into caller-owned storage. The boolean reports lookup success separately from the property value.

```lua
Unnamed_14859(nodeId: integer, property: output pointer): boolean
```

## Parameters

- `nodeId` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `property` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean. Reads a vehicle node property into caller-owned storage.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14859` is a placeholder. An idea? Open an issue.
