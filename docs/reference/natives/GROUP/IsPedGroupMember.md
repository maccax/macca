---
name: IsPedGroupMember
kind: native
category: GROUP
status: stable
confidence: strong
---

# IsPedGroupMember

Checks whether the ped belongs to the specified group.

```lua
IsPedGroupMember(ped: Ped, group: Group, includeIndirect: boolean = false): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.
- `includeIndirect` (boolean): true also tests indirect membership through a leader. Default is false.

## Returns

true if the ped belongs to the specified group, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsPedGroupMember(PlayerPedId(), GetPedGroupIndex(PlayerPedId())))
```

See also: RemoveGroup, SetPedAsGroupMember
