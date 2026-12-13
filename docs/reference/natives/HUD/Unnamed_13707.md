---
name: Unnamed_13707
kind: native
category: HUD
status: experimental
confidence: guess
---

# Unnamed_13707

Looks up a shared entry and reads a caller-supplied descriptor to test it.

```lua
Unnamed_13707(entryId: integer, descriptor: input pointer): boolean
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 1 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13707` is a placeholder. An idea? Open an issue.
