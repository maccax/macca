---
name: Unnamed_13583
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# Unnamed_13583

Looks up a byte-sized variant of a keyed player record and fills a three-word output.

```lua
Unnamed_13583(key: integer, variant: uint32, output: script reference): boolean
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.
- `variant` (uint32): Unsigned 32-bit value. Observed values: 0.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_13583` is a placeholder. An idea? Open an issue.
