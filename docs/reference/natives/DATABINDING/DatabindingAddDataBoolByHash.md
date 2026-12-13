---
name: DatabindingAddDataBoolByHash
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingAddDataBoolByHash

Creates a Boolean child entry in a UI data container.

```lua
DatabindingAddDataBoolByHash(parent: integer, entryHash: Hash, initialValue: boolean): uint32
```

## Parameters

- `parent` (integer): Handle of the parent UI data container.
- `entryHash` (Hash): Name or 32-bit hash of the child within its parent.
- `initialValue` (boolean): Initial Boolean. The observed initializations use false.

## Returns

Handle of the newly created UI data entry.

## Notes

Client only.

See also: DatabindingWriteDataBool, DatabindingReadDataBool, DatabindingRemoveDataEntry
