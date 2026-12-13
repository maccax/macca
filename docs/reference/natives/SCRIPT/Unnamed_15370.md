---
name: Unnamed_15370
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_15370

Returns the selected record or a fallback record and writes a success byte to the supplied output.

```lua
Unnamed_15370(recordId: uint32, foundOut: output buffer (1 bytes minimum)): internal reference
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `foundOut` (output buffer (1 bytes minimum)): Writable byte indicating whether the lookup succeeded.

## Returns

Internal reference to the selected record.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15370` is a placeholder. An idea? Open an issue.
