---
name: SetFormationAutoAssignPosition
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local group = GetPedGroupIndex(PlayerPedId())
SetFormationAutoAssignPosition(group, true)
```

See also: SetGroupFormation, GetGroupFormation, IsPedGroupLeader, GetPedAsGroupMember
