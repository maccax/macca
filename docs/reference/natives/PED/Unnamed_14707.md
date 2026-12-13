---
name: Unnamed_14707
kind: native
category: PED
status: experimental
confidence: guess
---

# Unnamed_14707

Submits a ped, a packed selector, a second key and several switches. A reserved low-word selector bypasses the normal path.

```lua
Unnamed_14707(ped: Ped, value2: integer, value3: integer, enabled4: boolean, enabled6: boolean, enabled7: boolean): uint32
```

## Parameters

- `ped` (Ped): Ped receiving the operation.
- `value2` (integer): Signed 32-bit input. Its valid application range is unresolved.
- `value3` (integer): Signed 32-bit input. Its valid application range is unresolved.
- `enabled4` (boolean): Switch accepting true or false.
- `enabled6` (boolean): Switch accepting true or false. Observed values (1).
- `enabled7` (boolean): Switch accepting true or false.

## Returns

Unsigned 32-bit result.

## Notes

The current result markers cannot retrieve this unsigned result. The example discards it.

Nobody knows its real name yet: `Unnamed_14707` is a placeholder. An idea? Open an issue.
