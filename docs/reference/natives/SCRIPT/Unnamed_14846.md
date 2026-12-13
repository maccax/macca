---
name: Unnamed_14846
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14846

Finds a record by identifier, writes a success byte and returns the record or a fallback record.

```lua
Unnamed_14846(recordId: uint32, foundOut: output buffer (1 bytes minimum)): internal reference
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `foundOut` (output buffer (1 bytes minimum)): Writable byte indicating whether the lookup succeeded.

## Returns

Internal reference to the selected record.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14846` is a placeholder. An idea? Open an issue.
