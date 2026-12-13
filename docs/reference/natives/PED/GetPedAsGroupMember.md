---
name: GetPedAsGroupMember
kind: native
category: PED
status: experimental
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

Client only.

See also: SetGroupFormation, GetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader
