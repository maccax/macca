---
name: DatabindingWriteDataBool
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# DatabindingWriteDataBool

Writes a Boolean to a UI data entry.

```lua
DatabindingWriteDataBool(entry: integer, value: boolean): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (boolean): New value stored in the entry. Its unit belongs to the UI field.

## Returns

No return value.

## Notes

Client only.

See also: DatabindingAddDataBoolByHash, DatabindingReadDataBool, DatabindingRemoveDataEntry
