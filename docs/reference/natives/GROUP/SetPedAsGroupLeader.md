---
name: SetPedAsGroupLeader
kind: native
category: GROUP
status: stable
confidence: strong
---

# SetPedAsGroupLeader

Makes the ped leader of the specified group.

```lua
SetPedAsGroupLeader(ped: Ped, group: Group, force: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.
- `force` (boolean): false may leave an existing leader in place. true requests replacement, subject to the group’s other conditions. Default is false.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function assignLeader(ped, group)
    if DoesGroupExist(group) then SetPedAsGroupLeader(ped, group, false) end
end
```

See also: SetPedAsGroupMember, GetPedAsGroupLeader
