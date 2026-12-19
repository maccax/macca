---
name: DatabindingAddDataFloatByHash
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# DatabindingAddDataFloatByHash

Creates a numeric UI data entry under a parent using the field key and an initial floating-point value.

```lua
DatabindingAddDataFloatByHash(parentId: integer, fieldKey: Hash, initialValue: number): uint32
```

## Parameters

- `parentId` (integer): Parent container for the new entry.
- `fieldKey` (Hash): Hash of the field to create.
- `initialValue` (number): Initial field value.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingAddDataFloatByHash(0, fieldKey, 1.0))
```

See also: DatabindingAddDataContainerByHash
