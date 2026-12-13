---
name: SetFormationAutoAssignPosition
kind: native
category: PED
status: experimental
confidence: strong
---

# SetFormationAutoAssignPosition

Controls automatic assignment of formation positions in the group.

```lua
SetFormationAutoAssignPosition(group: Group, enabled: boolean): void
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.

## Returns

No return value.

## Notes

Client only.

See also: SetGroupFormation, GetGroupFormation, IsPedGroupLeader, GetPedAsGroupMember
