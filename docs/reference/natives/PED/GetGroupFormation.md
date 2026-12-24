---
name: GetGroupFormation
kind: native
category: PED
status: stable
confidence: strong
---

# GetGroupFormation

Reads the group's formation identifier.

```lua
GetGroupFormation(group: Group): integer
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.

## Returns

Group's formation identifier.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local group = GetPedGroupIndex(PlayerPedId())
print(GetGroupFormation(group))
```

See also: SetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader, GetPedAsGroupMember
