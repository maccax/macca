---
name: GetScriptRecordProgress
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetScriptRecordProgress

Reads stored progress on channel 0 or 1. A missing record returns zero.

```lua
GetScriptRecordProgress(entryId: integer, selector: uint32): uint32
```

## Parameters

- `entryId` (integer): Progress record ID.
- `selector` (uint32): Progress channel, 0 or 1.

## Returns

The progress stored on channel 0 or 1, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordProgress(0, 0))
```
