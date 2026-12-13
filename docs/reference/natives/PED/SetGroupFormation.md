---
name: SetGroupFormation
kind: native
category: PED
status: experimental
confidence: strong
---

# SetGroupFormation

Selects the group’s formation if the formation identifier resolves.

```lua
SetGroupFormation(group: Group, formationId: integer): void
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `formationId` (integer): Formation selection index, 0 through 16. Only entries that map to a usable formation take effect. Observed values include 0, 7, 9.

## Returns

No return value.

## Notes

Client only.

See also: GetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader, GetPedAsGroupMember
