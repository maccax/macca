---
name: Unnamed_13947
kind: native
category: OBJECT
status: experimental
confidence: guess
---

# Unnamed_13947

Resolves an indexed child of an object record and copies its properties to caller-owned storage.

```lua
Unnamed_13947(recordId: integer, index: integer, output: script reference, option: integer): boolean
```

## Parameters

- `recordId` (integer): Identifier used to locate the record.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.
- `option` (integer): 32-bit integer. The valid domain is unresolved. Observed values: 0, 1.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_13947` is a placeholder. An idea? Open an issue.
