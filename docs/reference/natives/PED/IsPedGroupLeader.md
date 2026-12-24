---
name: IsPedGroupLeader
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local group = GetPedGroupIndex(PlayerPedId())
print(IsPedGroupLeader(PlayerPedId(), group))
```

See also: SetGroupFormation, GetGroupFormation, SetFormationAutoAssignPosition, GetPedAsGroupMember
