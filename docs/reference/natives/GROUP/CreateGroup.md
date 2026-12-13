---
name: CreateGroup
kind: native
category: GROUP
status: requires-vm-setting
confidence: strong
---

# CreateGroup

Creates a group that can receive a leader and members.

```lua
CreateGroup(): Group
```

## Returns

The newly created ped group handle.

## Notes

Client only. Requires the game script VM setting and an active script VM.

## Example

```lua
local group = CreateGroup()
if DoesGroupExist(group) then print(group) end
```

See also: SetPedAsGroupMember, DoesGroupExist, RemoveGroup
