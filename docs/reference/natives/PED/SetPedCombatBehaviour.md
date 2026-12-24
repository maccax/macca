---
name: SetPedCombatBehaviour
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatBehaviour

Assigns a combat behaviour to the ped.

```lua
SetPedCombatBehaviour(ped: Ped, behaviourHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `behaviourHash` (Hash): Identifier of a combat behaviour definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPedCombatBehaviour(PlayerPedId(), behaviourHash)
```

See also: DoesEntityExist, IsEntityAPed
