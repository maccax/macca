---
name: DatabindingWriteDataInt
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# DatabindingWriteDataInt

Writes a signed integer to a UI data entry.

```lua
DatabindingWriteDataInt(entry: integer, value: integer): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (integer): New value stored in the entry. Its unit belongs to the UI field. Seen in the game: 1, 2, 4, 6, 63, 600.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DatabindingWriteDataInt(0, 1)
```

See also: DatabindingAddDataIntByHash, DatabindingReadInt, DatabindingRemoveDataEntry
