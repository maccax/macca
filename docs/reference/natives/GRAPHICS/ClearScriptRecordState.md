---
name: ClearScriptRecordState
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# ClearScriptRecordState

Clears the current state of script records, their groups and related lists.

```lua
ClearScriptRecordState(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearScriptRecordState()
```
