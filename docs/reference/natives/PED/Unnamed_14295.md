---
name: Unnamed_14295
kind: native
category: PED
status: experimental
confidence: guess
---

# Unnamed_14295

Reads a multi-field descriptor, resolves the ped and applies the prepared action when its conditions succeed.

```lua
Unnamed_14295(ped: Ped, descriptor: input pointer): void
```

## Parameters

- `ped` (Ped): Handle of the target ped. An observed input source supplies a ped.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 52 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14295` is a placeholder. An idea? Open an issue.
