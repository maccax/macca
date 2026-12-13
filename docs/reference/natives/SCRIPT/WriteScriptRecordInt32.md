---
name: WriteScriptRecordInt32
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# WriteScriptRecordInt32

Writes a 32-bit integer to an indexed field when its descriptor declares integer type 4.

```lua
WriteScriptRecordInt32(recordId: uint32, fieldIndex: uint32, value: integer): void
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `fieldIndex` (uint32): Ordinal selecting the field descriptor. Observed literals include 2, 6, 5, 12, 1.
- `value` (integer): Value supplied to the operation. Its domain is unresolved.

## Returns

No return value.

## Notes

Experimental client call.
