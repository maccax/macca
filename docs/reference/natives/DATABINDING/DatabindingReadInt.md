---
name: DatabindingReadInt
kind: native
category: DATABINDING
status: experimental
confidence: verified
---

# DatabindingReadInt

Reads a signed integer from a UI data entry.

```lua
DatabindingReadInt(entry: integer): integer
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.

## Returns

Signed integer stored in the UI entry.

## Notes

Client only.

See also: DatabindingWriteDataInt, DatabindingAddDataIntByHash, DatabindingRemoveDataEntry
