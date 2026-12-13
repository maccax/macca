---
name: Unnamed_14019
kind: native
category: COLLECTABLE
status: experimental
confidence: guess
---

# Unnamed_14019

Reads an indexed property of a collectible record into the supplied output.

```lua
Unnamed_14019(key: integer, group: integer, selector: integer, index: integer, output: script reference): boolean
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.
- `group` (integer): 32-bit integer. The valid domain is unresolved.
- `selector` (integer): Selects a variant or field for this operation.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.

## Returns

Reads an indexed property of a collectible record into the supplied output.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_14019` is a placeholder. An idea? Open an issue.
