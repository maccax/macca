---
name: SetPedRelationshipGroupHash
kind: native
category: GROUP
status: stable
confidence: verified
---

# SetPedRelationshipGroupHash

Assigns a relationship group to the ped.

```lua
SetPedRelationshipGroupHash(ped: Ped, groupHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `groupHash` (Hash): Relationship group name or hash, e.g. "rel_player_ally".

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. The group has to be one the game knows: with a name of your own, create the group first (AddRelationshipGroup), otherwise nothing happens, without an error, and the ped keeps its own (seen in game on 23/12/2026). rel_player_enemy attacks the player, rel_player_ally is on their side, rel_player_like leaves them alone. The groups of the game are in [relationship-groups.md](../../relationship-groups.md).

## Example

```lua
local function makeAlly(ped)
    SetPedRelationshipGroupHash(ped, "rel_player_ally")
end
```

See also: AddRelationshipGroup, SetRelationshipBetweenGroups, GetRelationshipBetweenPeds
