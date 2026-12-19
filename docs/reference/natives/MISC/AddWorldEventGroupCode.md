---
name: AddWorldEventGroupCode
kind: native
category: MISC
status: experimental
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

Experimental client call.
