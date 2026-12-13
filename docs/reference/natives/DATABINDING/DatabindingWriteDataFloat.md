---
name: DatabindingWriteDataFloat
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingWriteDataFloat

Writes a floating-point value to a UI data entry.

```lua
DatabindingWriteDataFloat(entry: integer, value: number): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (number): New value stored in the entry. Its unit belongs to the UI field. Observed value 1.

## Returns

No return value.

## Notes

Client only.

See also: DatabindingRemoveDataEntry, DatabindingAddDataContainerFromPathByHash, DatabindingAddDataContainerByHash
