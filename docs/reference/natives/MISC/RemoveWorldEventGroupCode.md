---
name: RemoveWorldEventGroupCode
kind: native
category: MISC
status: stable
confidence: verified
---

# RemoveWorldEventGroupCode

Removes a group code by moving the last entry if needed. The order may change.

```lua
RemoveWorldEventGroupCode(groupId: integer, code: integer): boolean
```

## Parameters

- `groupId` (integer): World event group to update.
- `code` (integer): Nonzero code to remove.

## Returns

Boolean. Passes a record identifier and a copied 32-bit value to a registry operation and returns its condition.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- groupId: a world event group; 12: a code it holds.
if RemoveWorldEventGroupCode(groupId, 12) then print('done') end
```
