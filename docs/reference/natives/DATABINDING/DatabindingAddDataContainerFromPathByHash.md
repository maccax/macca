---
name: DatabindingAddDataContainerFromPathByHash
kind: native
category: DATABINDING
status: stable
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

Client only. The Lua form creates a child at the root. A non-empty parent path requires a native path descriptor. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingAddDataContainerFromPathByHash(entryHash))
```

See also: DatabindingRemoveDataEntry, DatabindingWriteDataFloat, DatabindingAddDataContainerByHash
