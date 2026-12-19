---
name: DatabindingReadDataBool
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# DatabindingReadDataBool

Reads a Boolean UI data entry.

```lua
DatabindingReadDataBool(entry: integer): boolean
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.

## Returns

Boolean stored in the entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingReadDataBool(0))
```

See also: DatabindingWriteDataBool, DatabindingAddDataBoolByHash, DatabindingRemoveDataEntry
