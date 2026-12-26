---
name: WriteScriptRecordValue64
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# WriteScriptRecordValue64

Writes an eight-byte value to a type-3 field of an existing script record. The field must belong to that record's schema.

```lua
WriteScriptRecordValue64(recordId: uint32, fieldIndex: uint32, value: int64): void
```

## Parameters

- `recordId` (uint32): Live script record identifier.
- `fieldIndex` (uint32): Zero-based field index in the record schema. The field type must match the writer. Seen in the game: 4.
- `value` (int64): Eight-byte input. Its encoding is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
WriteScriptRecordValue64(0, 4, 0)
```
