---
name: DatabindingReadDataBool
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# DatabindingReadDataBool

Reads a Boolean UI data entry.

```lua
DatabindingReadDataBool(entry: integer): boolean
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.

## Returns

Boolean stored in the entry.

## Notes

Client only.

See also: DatabindingWriteDataBool, DatabindingAddDataBoolByHash, DatabindingRemoveDataEntry
