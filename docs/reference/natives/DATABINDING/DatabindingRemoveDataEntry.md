---
name: DatabindingRemoveDataEntry
kind: native
category: DATABINDING
status: stable
confidence: strong
---

# DatabindingRemoveDataEntry

Removes a UI data entry from its container.

```lua
DatabindingRemoveDataEntry(entry: integer): void
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DatabindingRemoveDataEntry(0)
```

See also: DatabindingWriteDataBool, DatabindingAddDataBoolByHash, DatabindingReadDataBool, DatabindingWriteDataInt
