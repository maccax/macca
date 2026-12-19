---
name: DatabindingAddDataIntByHash
kind: native
category: DATABINDING
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingAddDataIntByHash(0, entryHash, 0))
```

See also: DatabindingWriteDataInt, DatabindingReadInt, DatabindingRemoveDataEntry
