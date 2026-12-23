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

- `relationship` (uint32): Directional relationship code, 0-5. Value 5 is hostile.
- `sourceGroup` (Hash): Relationship group whose attitude changes.
- `targetGroup` (Hash): Relationship group toward which the attitude applies.

## Returns

No return value.

## Notes

Client only. It does nothing, without an error, when both groups are groups of the game, such as REL_GANG_KOLT_AND_ASSOCIATES and PLAYER: at least one of the two has to be yours (seen in game on 23/12/2026).

## Example

```lua
local function setHostile(sourceGroup, targetGroup)
    SetRelationshipBetweenGroups(5, sourceGroup, targetGroup)
end
```

See also: GetPedRelationshipGroupDefaultHash, SetPedRelationshipGroupHash
