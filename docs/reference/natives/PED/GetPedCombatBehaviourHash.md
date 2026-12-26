---
name: GetPedCombatBehaviourHash
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedCombatBehaviourHash

Reads the combat behaviour key associated with the ped. A missing record returns zero.

```lua
GetPedCombatBehaviourHash(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Ped in the world.

## Returns

The ped's combat behavior key, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedCombatBehaviourHash(PlayerPedId()))
```
