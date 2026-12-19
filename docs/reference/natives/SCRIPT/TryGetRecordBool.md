---
name: TryGetRecordBool
kind: native
category: SCRIPT
status: experimental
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
- `selector` (uint32): Lookup selector, range unconfirmed.

## Returns

- `found` (boolean): True if the field could be read as the requested type.
- `output` (boolean): Boolean field value.

## Notes

Client only.
