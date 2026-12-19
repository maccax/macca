---
name: RemoveWorldEventGroupCode
kind: native
category: MISC
status: experimental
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

Experimental client call.
