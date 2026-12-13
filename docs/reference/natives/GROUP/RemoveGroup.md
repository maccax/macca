---
name: RemoveGroup
kind: native
category: GROUP
status: requires-vm-setting
confidence: strong
---

# RemoveGroup

Removes the specified ped group.

```lua
RemoveGroup(group: Group): void
```

## Parameters

- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.

## Returns

No return value.

## Notes

Client only. Requires the game script VM setting and an active script VM.

## Example

```lua
local function removeOwnedGroup(group)
    if DoesGroupExist(group) then RemoveGroup(group) end
end
```

See also: SetPedCanTeleportToGroupLeader, IsPedGroupMember
