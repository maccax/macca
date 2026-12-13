---
name: Unnamed_15201
kind: native
category: UNKNOWN
status: experimental
confidence: guess
---

# Unnamed_15201

Reads an entry by zero-based index in group 0, 1 or 2. Out-of-range selections produce an empty record.

```lua
Unnamed_15201(recordKey: integer, group: integer, index: integer): opaque record
```

## Parameters

- `recordKey` (integer): Key of an entry in the shared registry.
- `group` (integer): 32-bit integer. The valid domain is unresolved. Observed values: 0, 2.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.

## Returns

Reads an entry by zero-based index in group 0, 1 or 2. Out-of-range selections produce an empty record.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_15201` is a placeholder. An idea? Open an issue.
