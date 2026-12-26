---
name: RemoveScriptRecordFlags
kind: native
category: ENTITY
status: stable
confidence: verified
---

# RemoveScriptRecordFlags

Clears the selected record flags and leaves other flags unchanged. Reports a change only if a flag was cleared.

```lua
RemoveScriptRecordFlags(recordId: uint32, mask: uint32): void
```

## Parameters

- `recordId` (uint32): Record ID.
- `mask` (uint32): Mask of flags to clear.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveScriptRecordFlags(0, 0)
```
