---
name: SetPedCanTeleportToGroupLeader
kind: native
category: GROUP
status: stable
confidence: strong
---

# SetPedCanTeleportToGroupLeader

Sets whether a distant group member may teleport back to its leader.

```lua
SetPedCanTeleportToGroupLeader(ped: Ped, group: Group, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.
- `enabled` (boolean): true lets this group member rejoin its leader by teleporting.

## Returns

No return value.

## Notes

Client only. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local function letMemberCatchUp(ped, group)
    if IsPedGroupMember(ped, group) then SetPedCanTeleportToGroupLeader(ped, group, true) end
end
```

See also: GetPedGroupIndex, RemoveGroup
