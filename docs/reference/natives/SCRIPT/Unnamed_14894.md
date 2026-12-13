---
name: Unnamed_14894
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_14894

Looks up a record, writes a success indicator and returns the record pointer or a fallback.

```lua
Unnamed_14894(recordId: uint32, foundOut: output buffer (1 bytes minimum)): internal reference
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `foundOut` (output buffer (1 bytes minimum)): Writable byte indicating whether the lookup succeeded.

## Returns

Internal reference to the selected record.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14894` is a placeholder. An idea? Open an issue.
