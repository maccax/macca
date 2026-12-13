---
name: GetPedRelationshipGroupDefaultHash
kind: native
category: GROUP
status: stable
confidence: strong
---

# GetPedRelationshipGroupDefaultHash

Returns the hash of the ped’s default relationship group.

```lua
GetPedRelationshipGroupDefaultHash(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The hash of the ped’s default relationship group.

## Notes

Client only.

## Example

```lua
print(GetPedRelationshipGroupDefaultHash(PlayerPedId()))
```

See also: GetPedRelationshipGroupHash, SetRelationshipBetweenGroups
