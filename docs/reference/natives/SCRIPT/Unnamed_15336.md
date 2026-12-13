---
name: Unnamed_15336
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_15336

Searches by code and copies three 32-bit header words on success. A missing entry leaves the output untouched.

```lua
Unnamed_15336(recordCode: uint32, headerOut: output buffer (12 bytes minimum)): boolean
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `headerOut` (output buffer (12 bytes minimum)): Writable caller-owned header storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15336` is a placeholder. An idea? Open an issue.
