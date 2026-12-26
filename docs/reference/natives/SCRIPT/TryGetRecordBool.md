---
name: TryGetRecordBool
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# TryGetRecordBool

Reads a boolean field from a record.

```lua
TryGetRecordBool(recordKey: uint32, fieldKey: uint32, selector: uint32): (boolean, boolean)
```

## Parameters

- `recordKey` (uint32): Key of the record to read.
- `fieldKey` (uint32): Key of the requested field.
- `selector` (uint32): Lookup selector, range not confirmed yet.

## Returns

- `found` (boolean): True if the field could be read as the requested type.
- `output` (boolean): Boolean field value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, output = TryGetRecordBool(0, 0, 0)
print(found, output)
```
