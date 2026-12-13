---
name: TryGetRecordBool
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# TryGetRecordBool

Looks up a typed field and writes its value to the caller's output on success.

```lua
TryGetRecordBool(recordKey: integer, fieldKey: integer, output: script reference, selector: integer): boolean
```

## Parameters

- `recordKey` (integer): Key of an entry in the shared registry.
- `fieldKey` (integer): 32-bit integer. The valid domain is unresolved.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.
- `selector` (integer): Selects a variant or field for this operation.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.
