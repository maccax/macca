---
name: Unnamed_13891
kind: native
category: INVENTORY
status: experimental
confidence: guess
---

# Unnamed_13891

Copies fields from an input record into a validated inventory collection entry and reports success.

```lua
Unnamed_13891(collectionIndex: integer, data: input buffer): boolean
```

## Parameters

- `collectionIndex` (integer): Index of a valid inventory collection slot.
- `data` (input buffer): Payload supplied by the caller. Its complete field layout is unresolved.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_13891` is a placeholder. An idea? Open an issue.
