---
name: Unnamed_14314
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14314

Copies a 160-byte record into caller-owned storage if the identifier resolves. The result reports whether a source was found.

```lua
Unnamed_14314(recordId: uint32, recordOut: output buffer (160 bytes minimum)): boolean
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `recordOut` (output buffer (160 bytes minimum)): Writable caller-owned record storage.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_14314` is a placeholder. An idea? Open an issue.
