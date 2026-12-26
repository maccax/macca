---
name: SelectScriptRecordVariant
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# SelectScriptRecordVariant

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SelectScriptRecordVariant(0, 0)
```
