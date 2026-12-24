---
name: SetRelationshipBetweenGroups
kind: native
category: GROUP
status: stable
confidence: verified
---

# SetRelationshipBetweenGroups

Sets one group's relationship toward another. Call again with the groups reversed for reciprocity.

```lua
SetRelationshipBetweenGroups(relationship: uint32, sourceGroup: Hash, targetGroup: Hash): void
```

## Parameters

- `relationship` (uint32): What the first group feels for the second, by its number: [numbers.md](../../numbers.md) has the 6 of them. 5 is hatred.
- `sourceGroup` (Hash): Relationship group whose attitude changes.
- `targetGroup` (Hash): Relationship group toward which the attitude applies.

## Returns

No return value.

## Notes

Client only. It does nothing, without an error, between two groups of the game, such as REL_GANG_KOLT_AND_ASSOCIATES and PLAYER, nor with a name the game does not know (seen in game on 23/12/2026). With a group of yours (AddRelationshipGroup), it works both ways: toward another of yours, and toward a group of the game.

## Example

```lua
local function setHostile(sourceGroup, targetGroup)
    SetRelationshipBetweenGroups(5, sourceGroup, targetGroup)
end
```

See also: AddRelationshipGroup, SetPedRelationshipGroupHash, GetRelationshipBetweenPeds
