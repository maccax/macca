---
name: SelectScriptRecordVariant
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# SelectScriptRecordVariant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Selects a defined variant if its priority is at least as high as the current variant's priority.

```lua
SelectScriptRecordVariant(recordId: uint32, variantKey: uint32): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `variantKey` (uint32): Key of a variant defined for this record.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- variantKey: key of a variant defined for this record
SelectScriptRecordVariant(recordId, variantKey)
```
