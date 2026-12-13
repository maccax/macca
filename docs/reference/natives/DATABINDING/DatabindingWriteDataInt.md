---
name: DatabindingWriteDataInt
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# DatabindingWriteDataInt

Writes a signed integer to a UI data entry.

```lua
DatabindingWriteDataInt(entry: integer, value: integer): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (integer): New value stored in the entry. Its unit belongs to the UI field. Observed values 1, 2, 4, 6, 63, 600.

## Returns

No return value.

## Notes

Client only.

See also: DatabindingAddDataIntByHash, DatabindingReadInt, DatabindingRemoveDataEntry
