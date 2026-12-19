---
name: DatabindingReadInt
kind: native
category: DATABINDING
status: stable
confidence: verified
---

# DatabindingReadInt

Reads a signed integer from a UI data entry.

```lua
DatabindingReadInt(entry: integer): integer
```

## Parameters

- `entry` (integer): Handle of an existing UI data entry of the required type.

## Returns

Signed integer stored in the UI entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DatabindingReadInt(0))
```

See also: DatabindingWriteDataInt, DatabindingAddDataIntByHash, DatabindingRemoveDataEntry
