---
name: GetPedRelationshipGroupHash
kind: native
category: GROUP
status: stable
confidence: strong
---

# GetPedRelationshipGroupHash

Returns the hash of the ped's current relationship group.

```lua
GetPedRelationshipGroupHash(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The hash of the ped's current relationship group.

## Notes

Client only.

## Example

```lua
print(GetPedRelationshipGroupHash(PlayerPedId()))
```

See also: GetRelationshipBetweenPeds, GetPedRelationshipGroupDefaultHash
