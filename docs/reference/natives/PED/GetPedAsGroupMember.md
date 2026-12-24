---
name: GetPedAsGroupMember
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedAsGroupMember

Returns the ped in the specified group-member slot.

```lua
GetPedAsGroupMember(group: Group, memberIndex: integer): Ped
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `memberIndex` (integer): Slot in the group's member list.

## Returns

Handle of the group member at that slot, or 0 when absent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local group = GetPedGroupIndex(PlayerPedId())
print(GetPedAsGroupMember(group, 0))
```

See also: SetGroupFormation, GetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader
