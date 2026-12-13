---
name: DoesGroupExist
kind: native
category: GROUP
status: stable
confidence: strong
---

# DoesGroupExist

Checks whether the specified ped group exists.

```lua
DoesGroupExist(group: Group): boolean
```

## Parameters

- `group` (Group): Ped group handle, such as the result of GetPedGroupIndex.

## Returns

true if the specified ped group exists, otherwise false.

## Notes

Client only.

## Example

```lua
print(DoesGroupExist(GetPedGroupIndex(PlayerPedId())))
```

See also: GetPedAsGroupLeader, CreateGroup
