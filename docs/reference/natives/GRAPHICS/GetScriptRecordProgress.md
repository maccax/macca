---
name: GetScriptRecordProgress
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# GetScriptRecordProgress

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads stored progress on channel 0 or 1. A missing record returns zero.

```lua
GetScriptRecordProgress(entryId: integer, selector: uint32): uint32
```

## Parameters

- `entryId` (integer): Progress record ID.
- `selector` (uint32): Progress channel, 0 or 1.

## Returns

Reads stored progress on channel 0 or 1. A missing record returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryId: progress record ID
-- selector: progress channel, 0 or 1
print(GetScriptRecordProgress(entryId, selector))
```
