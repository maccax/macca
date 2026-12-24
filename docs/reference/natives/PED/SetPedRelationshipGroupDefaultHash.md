---
name: SetPedRelationshipGroupDefaultHash
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedRelationshipGroupDefaultHash

Sets the ped's default relationship group.

```lua
SetPedRelationshipGroupDefaultHash(ped: Ped, groupHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `groupHash` (Hash): Identifier of a relationship group.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- this character is with the police, even after a change of group
local function withThePolice(ped)
    SetPedRelationshipGroupDefaultHash(ped, 'COP')
end
```

See also: DoesEntityExist, IsEntityAPed
