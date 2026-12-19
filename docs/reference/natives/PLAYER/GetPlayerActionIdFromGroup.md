---
name: GetPlayerActionIdFromGroup
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerActionIdFromGroup

Looks up the action matching a key in a group. Returns zero if the group or key is missing.

```lua
GetPlayerActionIdFromGroup(groupId: integer, entryCode: uint32): integer
```

## Parameters

- `groupId` (integer): Player action group identifier.
- `entryCode` (uint32): Key of the entry in the selected collection.

## Returns

Integer from the matching entry, or zero if absent.

## Notes

Experimental client call.

See also: Unnamed_14533
