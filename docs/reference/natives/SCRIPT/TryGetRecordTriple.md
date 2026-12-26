---
name: TryGetRecordTriple
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# TryGetRecordTriple

Reads three float components from a record field.

```lua
TryGetRecordTriple(recordKey: uint32, fieldKey: uint32, selector: uint32): (boolean, bytes[16])
```

## Parameters

- `recordKey` (uint32): Key of the record to read.
- `fieldKey` (uint32): Key of the requested field.
- `selector` (uint32): Lookup selector, range not confirmed yet.

## Returns

- `found` (boolean): True if the field could be read as the requested type.
- `output` (bytes[16]): Three consecutive floats.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, output = TryGetRecordTriple(0, 0, 0)
print(found, output)
```
