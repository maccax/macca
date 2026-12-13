---
name: Unnamed_14121
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14121

Tests a caller-supplied buffer against the selected record. The switch bypasses an additional record check.

```lua
Unnamed_14121(selector: uint32, buffer: input buffer, bypassCheck: boolean): boolean
```

## Parameters

- `selector` (uint32): Code selecting an entry, mode or field.
- `buffer` (input buffer): Readable data supplied by the caller for the comparison.
- `bypassCheck` (boolean): True skips the additional check.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14121` is a placeholder. An idea? Open an issue.
