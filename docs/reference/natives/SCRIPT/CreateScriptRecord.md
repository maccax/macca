---
name: CreateScriptRecord
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# CreateScriptRecord

Creates a script record using a registered schema and returns its identifier. The spare slot is ignored.

```lua
CreateScriptRecord(schemaKey: Hash): uint32
```

## Parameters

- `schemaKey` (Hash): Key of the record schema. 32-bit identifier for the lookup. Observed values (0x87B92255).

## Returns

Unsigned 32-bit result.

## Notes

The current result markers cannot retrieve this unsigned result. The example discards it.
