---
name: Unnamed_14024
kind: native
category: ITEMDATABASE
status: experimental
confidence: guess
---

# Unnamed_14024

Processes item data using the shared item registry. A zero primary input or missing registry gives false.

```lua
Unnamed_14024(code: integer, descriptor: in/out pointer): boolean
```

## Parameters

- `code` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `descriptor` (in/out pointer): Data supplied by the caller. Its layout must be established.

## Returns

Boolean. A zero primary input or missing registry gives false.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14024` is a placeholder. An idea? Open an issue.
