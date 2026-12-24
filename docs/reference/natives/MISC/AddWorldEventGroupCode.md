---
name: AddWorldEventGroupCode
kind: native
category: MISC
status: stable
confidence: verified
---

# AddWorldEventGroupCode

Adds a missing code to the world event group. The boolean alone does not confirm insertion.

```lua
AddWorldEventGroupCode(groupId: integer, code: integer): boolean
```

## Parameters

- `groupId` (integer): World event group to update.
- `code` (integer): Nonzero code to add once.

## Returns

Boolean.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- groupId: a world event group; code: any number but 0.
if AddWorldEventGroupCode(groupId, 12) then print('done') end
```
