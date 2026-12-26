---
name: ClearSharedScriptRecordFlags
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearSharedScriptRecordFlags(0)
```
