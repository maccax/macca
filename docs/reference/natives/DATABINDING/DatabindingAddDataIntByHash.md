---
name: DatabindingAddDataIntByHash
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingAddDataIntByHash

Creates a signed-integer child entry in a UI data container.

```lua
DatabindingAddDataIntByHash(parent: integer, entryHash: Hash, initialValue: integer): uint32
```

## Parameters

- `parent` (integer): Handle of the parent UI data container.
- `entryHash` (Hash): Name or 32-bit hash of the child within its parent.
- `initialValue` (integer): Initial signed integer. Examples include 0, 5, 63 and 1000.

## Returns

Handle of the newly created UI data entry.

## Notes

Client only.

See also: DatabindingWriteDataInt, DatabindingReadInt, DatabindingRemoveDataEntry
