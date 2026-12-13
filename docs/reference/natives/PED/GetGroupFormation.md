---
name: GetGroupFormation
kind: native
category: PED
status: experimental
confidence: strong
---

# GetGroupFormation

Reads the group’s formation identifier.

```lua
GetGroupFormation(group: Group): integer
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.

## Returns

Group’s formation identifier.

## Notes

Client only.

See also: SetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader, GetPedAsGroupMember
