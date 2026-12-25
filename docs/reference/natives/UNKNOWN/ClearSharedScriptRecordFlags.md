---
name: ClearSharedScriptRecordFlags
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ClearSharedScriptRecordFlags

Clears shared flags and notifies listeners only on a change.

```lua
ClearSharedScriptRecordFlags(mask: integer): void
```

## Parameters

- `mask` (integer): Mask of flags to remove.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mask: mask of flags to remove
ClearSharedScriptRecordFlags(mask)
```
