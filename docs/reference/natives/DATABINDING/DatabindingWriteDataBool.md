---
name: DatabindingWriteDataBool
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# DatabindingWriteDataBool

Writes a Boolean to a UI data entry.

```lua
DatabindingWriteDataBool(entry: integer, value: boolean): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.
- `value` (boolean): New value stored in the entry. Its unit belongs to the UI field.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DatabindingWriteDataBool(0, true)
```

See also: DatabindingAddDataBoolByHash, DatabindingReadDataBool, DatabindingRemoveDataEntry
