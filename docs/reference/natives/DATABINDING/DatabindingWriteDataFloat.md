---
name: DatabindingWriteDataFloat
kind: native
category: DATABINDING
status: stable
confidence: strong
---

# DatabindingWriteDataFloat

Writes a floating-point value to a UI data entry.

```lua
DatabindingWriteDataFloat(entry: integer, value: number): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (number): New value stored in the entry. Its unit belongs to the UI field. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DatabindingWriteDataFloat(0, 1.0)
```

See also: DatabindingRemoveDataEntry, DatabindingAddDataContainerFromPathByHash, DatabindingAddDataContainerByHash
