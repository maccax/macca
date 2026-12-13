---
name: TryGetRecordTriple
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# TryGetRecordTriple

Reads another field type through the same keyed lookup and reports conversion success.

```lua
TryGetRecordTriple(recordKey: integer, fieldKey: integer, output: script reference, selector: integer): boolean
```

## Parameters

- `recordKey` (integer): Key of an entry in the shared registry.
- `fieldKey` (integer): 32-bit integer. The valid domain is unresolved.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.
- `selector` (integer): Selects a variant or field for this operation.

## Returns

Reads another field type through the same keyed lookup and reports conversion success.

## Notes

A complete Lua binding is unavailable.
