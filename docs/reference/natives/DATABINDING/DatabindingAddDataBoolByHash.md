---
name: DatabindingAddDataBoolByHash
kind: native
category: DATABINDING
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingAddDataBoolByHash(0, entryHash, true))
```

See also: DatabindingWriteDataBool, DatabindingReadDataBool, DatabindingRemoveDataEntry
