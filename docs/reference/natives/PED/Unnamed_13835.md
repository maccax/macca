---
name: Unnamed_13835
kind: native
category: PED
status: experimental
confidence: guess
---

# Unnamed_13835

Copies an indexed record for a ped to the caller’s output. The index must be below the number of entries.

```lua
Unnamed_13835(recordKey: integer, index: integer, ped: Ped, output: script reference): boolean
```

## Parameters

- `recordKey` (integer): Key of an entry in the shared registry.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence. Observed values: 0.
- `ped` (Ped): Current ped handle.
- `output` (script reference): Caller-owned writable output. Its complete layout is unresolved.

## Returns

The outcome of the test described here.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_13835` is a placeholder. An idea? Open an issue.
