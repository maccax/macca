---
name: Unnamed_13835
kind: native
category: PED
status: experimental
confidence: strong
---

# Unnamed_13835

Copies an indexed record for a ped to the caller's output. The index must be below the number of entries.

```lua
Unnamed_13835(recordKey: integer, index: integer, ped: Ped): (boolean, bytes[256])
```

## Parameters

- `recordKey` (integer): Key of an entry in the shared registry.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence.
- `ped` (Ped): Current ped handle.

## Returns

- `result` (boolean): result
- `output` (bytes[256]): output

## Notes

Client only.

Nobody knows its real name yet: `Unnamed_13835` is a placeholder. An idea? Open an issue.
