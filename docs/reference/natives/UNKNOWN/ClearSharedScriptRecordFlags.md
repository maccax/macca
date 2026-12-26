---
name: ClearSharedScriptRecordFlags
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# ClearSharedScriptRecordFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
