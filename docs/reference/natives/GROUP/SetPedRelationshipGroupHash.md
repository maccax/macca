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

No return value.

## Notes

Client and server. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
local function makeAlly(ped)
    SetPedRelationshipGroupHash(ped, "rel_player_ally")
end
```

See also: SetRelationshipBetweenGroups, GetRelationshipBetweenPeds
