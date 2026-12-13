---
name: Unnamed_15161
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_15161

Fills an output descriptor for a matching script context and reports success.

```lua
Unnamed_15161(contextId: integer, descriptor: output pointer): boolean
```

## Parameters

- `contextId` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `descriptor` (output pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 28 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetIdOfThisThread

Nobody knows its real name yet: `Unnamed_15161` is a placeholder. An idea? Open an issue.
