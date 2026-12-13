---
name: GetPedAsGroupLeader
kind: native
category: GROUP
status: stable
confidence: strong
---

# GetPedAsGroupLeader

Returns the ped handle of the group leader.

```lua
GetPedAsGroupLeader(group: Group): Ped
```

## Parameters

- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.

## Returns

The ped handle of the group leader.

## Notes

Client only.

## Example

```lua
print(GetPedAsGroupLeader(GetPedGroupIndex(PlayerPedId())))
```

See also: SetPedAsGroupLeader, DoesGroupExist
