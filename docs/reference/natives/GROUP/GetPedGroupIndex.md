---
name: GetPedGroupIndex
kind: native
category: GROUP
status: stable
confidence: verified
---

# GetPedGroupIndex

Returns the group handle associated with the ped.

```lua
GetPedGroupIndex(ped: Ped): Group
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The group handle associated with the ped.

## Notes

Client only.

## Example

```lua
print(GetPedGroupIndex(PlayerPedId()))
```

See also: CreateGroup, SetPedCanTeleportToGroupLeader
