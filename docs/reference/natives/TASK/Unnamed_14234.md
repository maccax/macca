---
name: Unnamed_14234
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_14234

Applies an interaction descriptor to a ped and reports whether the operation was accepted.

```lua
Unnamed_14234(ped: Ped, descriptor: input pointer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 96 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14234` is a placeholder. An idea? Open an issue.
