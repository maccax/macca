---
name: TryGetRecordTriple
kind: native
category: SCRIPT
status: experimental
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
- `selector` (uint32): Lookup selector, range unconfirmed.

## Returns

- `found` (boolean): True if the field could be read as the requested type.
- `output` (bytes[16]): Three consecutive floats.

## Notes

Client only.
