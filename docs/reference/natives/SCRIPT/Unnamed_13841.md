---
name: Unnamed_13841
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_13841

Writes a lookup success byte and returns the selected record or a fallback.

```lua
Unnamed_13841(recordId: uint32, foundOut: output buffer (1 bytes minimum)): internal reference
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `foundOut` (output buffer (1 bytes minimum)): Writable byte indicating whether the lookup succeeded.

## Returns

Internal reference to the selected record.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_13841` is a placeholder. An idea? Open an issue.
