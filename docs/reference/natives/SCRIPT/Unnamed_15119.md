---
name: Unnamed_15119
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_15119

Searches a sorted group of entries, invokes the matched entry and writes the integer result through the output argument.

```lua
Unnamed_15119(recordCode: uint32, lookupCode: uint32, valueOut: output buffer (4 bytes minimum)): boolean
```

## Parameters

- `recordCode` (uint32): Code identifying the requested record.
- `lookupCode` (uint32): Key used in the lookup.
- `valueOut` (output buffer (4 bytes minimum)): Writable caller-owned value storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15119` is a placeholder. An idea? Open an issue.
