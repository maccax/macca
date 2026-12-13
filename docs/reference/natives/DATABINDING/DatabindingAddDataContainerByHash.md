---
name: DatabindingAddDataContainerByHash
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingAddDataContainerByHash

Creates a named child container under an existing UI data container.

```lua
DatabindingAddDataContainerByHash(parent: integer, entryHash: Hash): uint32
```

## Parameters

- `parent` (integer): Handle of the parent UI data container.
- `entryHash` (Hash): Name or 32-bit hash of the child within its parent.

## Returns

Handle of the newly created UI data entry.

## Notes

Client only.

See also: DatabindingRemoveDataEntry, DatabindingWriteDataFloat, DatabindingAddDataContainerFromPathByHash
