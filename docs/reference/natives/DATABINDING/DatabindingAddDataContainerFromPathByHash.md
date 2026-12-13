---
name: DatabindingAddDataContainerFromPathByHash
kind: native
category: DATABINDING
status: experimental
confidence: strong
---

# DatabindingAddDataContainerFromPathByHash

Creates a child UI data container under a parent identified by path.

```lua
DatabindingAddDataContainerFromPathByHash(entryHash: Hash): uint32
```

## Parameters

- `entryHash` (Hash): Name or 32-bit hash of the child within its parent.

## Returns

Handle of the newly created UI data entry.

## Notes

The Lua form creates a child at the root. A non-empty parent path requires a native path descriptor.

See also: DatabindingRemoveDataEntry, DatabindingWriteDataFloat, DatabindingAddDataContainerByHash
