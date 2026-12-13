---
name: IsPedGroupLeader
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedGroupLeader

Checks whether the ped leads the specified group.

```lua
IsPedGroupLeader(ped: Ped, group: Group): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.

## Returns

true if the ped leads the specified group, otherwise false.

## Notes

Client only.

See also: SetGroupFormation, GetGroupFormation, SetFormationAutoAssignPosition, GetPedAsGroupMember
