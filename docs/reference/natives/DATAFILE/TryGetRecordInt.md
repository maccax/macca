---
name: TryGetRecordInt
kind: native
category: DATAFILE
status: stable
confidence: verified
---

# TryGetRecordInt

Reads an integer field, or converts a supported floating-point field to a signed integer, into the caller's output word.

```lua
TryGetRecordInt(recordId: uint32, fieldKey: uint32, selector: uint32): (boolean, integer)
```

## Parameters

- `recordId` (uint32): Key of the record to read.
- `fieldKey` (uint32): Key of the requested field.
- `selector` (uint32): Lookup selector, range unconfirmed.

## Returns

- `found` (boolean): True if the field could be read as the requested type.
- `integerOutput` (integer): Integer read directly or obtained by truncation.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, integerOutput = TryGetRecordInt(0, 0, 0)
print(found, integerOutput)
```
