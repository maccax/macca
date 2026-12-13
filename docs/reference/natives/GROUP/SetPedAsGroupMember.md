---
name: SetPedAsGroupMember
kind: native
category: GROUP
status: stable
confidence: strong
---

# SetPedAsGroupMember

Adds the ped to the specified group.

```lua
SetPedAsGroupMember(ped: Ped, group: Group): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function joinGroup(ped, group)
    SetPedAsGroupMember(ped, group)
    return IsPedGroupMember(ped, group)
end
```

See also: IsPedGroupMember, SetPedAsGroupLeader
