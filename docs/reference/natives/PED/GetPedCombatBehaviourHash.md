---
name: GetPedCombatBehaviourHash
kind: native
category: PED
status: experimental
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

Reads the combat behaviour key associated with the ped. A missing record returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPedCombatBehaviourHash(PlayerPedId()))
```
