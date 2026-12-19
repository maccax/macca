---
name: GetPlayerActionCountInGroup
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetPlayerActionCountInGroup

Returns the number of action entries in the group, or zero if the group is missing.

```lua
GetPlayerActionCountInGroup(groupId: integer): integer
```

## Parameters

- `groupId` (integer): Player action group identifier.

## Returns

An integer field from the resolved player action group.

## Notes

Experimental client call.
