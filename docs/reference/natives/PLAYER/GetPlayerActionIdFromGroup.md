---
name: GetPlayerActionIdFromGroup
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionIdFromGroup(0, 0))
```

See also: GetPlayerActionByGroupAndHash
