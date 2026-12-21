---
name: ClearWorldEventGroupCodes
kind: native
category: CAM
status: stable
confidence: verified
---

# ClearWorldEventGroupCodes

Clears all codes from the specified world event group.

```lua
ClearWorldEventGroupCodes(groupId: integer): void
```

## Parameters

- `groupId` (integer): World event group ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearWorldEventGroupCodes(0)
```
