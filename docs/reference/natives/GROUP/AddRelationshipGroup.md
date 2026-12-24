---
name: AddRelationshipGroup
kind: native
category: GROUP
status: stable
confidence: verified
---

# AddRelationshipGroup

Creates a relationship group of your own. Peds of a group that hates another attack it by themselves.

```lua
AddRelationshipGroup(groupHash: Hash): (boolean, Hash)
```

## Parameters

- `groupHash` (Hash): The name of your group, e.g. "zombies", or its hash.

## Returns

- `result` (boolean): true when the group exists, created now or already there.
- `groupOut` (Hash): The hash of the group, the same as GetHashKey(name).

## Notes

Client only. Each game has its own groups: create yours in the client script, which runs in every player's game. Creating it twice does nothing more. Seen in game on 23/12/2026: two peds of two created groups that hate each other fight after 0.2 seconds, and one that hates the player attacks after 0.7. Without the creation, a name of your own is ignored.

## Example

```lua
-- The zombies hate the player, and the player's allies.
local function zombie(ped)
    AddRelationshipGroup('zombies')
    SetRelationshipBetweenGroups(5, 'zombies', GetPedRelationshipGroupHash(PlayerPedId()))
    SetRelationshipBetweenGroups(5, 'zombies', 'rel_player_ally')
    SetPedRelationshipGroupHash(ped, 'zombies')
end
```

See also: SetRelationshipBetweenGroups, SetPedRelationshipGroupHash, RemoveRelationshipGroup
