---
name: TryGetRecordInt
kind: native
category: DATAFILE
status: stable
confidence: verified
---

# TryGetRecordInt

Reads a whole number in a record.

```lua
TryGetRecordInt(recordId: uint32, fieldKey: uint32, selector: uint32): (boolean, integer)
```

## Parameters

- `recordId` (uint32): Key of the record to read.
- `fieldKey` (uint32): Key of the requested field.
- `selector` (uint32): Lookup selector, range not confirmed yet.

## Returns

- `found` (boolean): True when the game found it.
- `value` (integer): The number; a decimal one loses its decimals.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, value = TryGetRecordInt(0, 0, 0)
print(found, value)
```
