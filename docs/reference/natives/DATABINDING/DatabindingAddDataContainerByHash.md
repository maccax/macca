---
name: DatabindingAddDataContainerByHash
kind: native
category: DATABINDING
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingAddDataContainerByHash(0, entryHash))
```

See also: DatabindingRemoveDataEntry, DatabindingWriteDataFloat, DatabindingAddDataContainerFromPathByHash
