---
name: Unnamed_14380
kind: native
category: VOLUME
status: experimental
confidence: guess
---

# Unnamed_14380

Processes a structured volume-lock request and returns a status from its low byte.

```lua
Unnamed_14380(descriptor: input pointer): uint32
```

## Parameters

- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established.

## Returns

Unsigned integer. Processes a structured volume-lock request and returns a status from its low byte.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14380` is a placeholder. An idea? Open an issue.
