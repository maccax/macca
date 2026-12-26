---
name: GetPedCombatBehaviourHash
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedCombatBehaviourHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
