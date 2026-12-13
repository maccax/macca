---
name: Unnamed_15213
kind: native
category: EVENT
status: experimental
confidence: strong
---

# Unnamed_15213

Reads a saved deadline for an event identifier. The output is written on success and the boolean reports the lookup result.

```lua
Unnamed_15213(entryId: integer, deadline: output pointer): boolean
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.
- `deadline` (output pointer): Writable output storage in position 2. Its exact role is unresolved. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean. Reads a saved deadline for an event identifier.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15213` is a placeholder. An idea? Open an issue.
