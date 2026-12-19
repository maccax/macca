---
name: SetPedCombatBehaviourOverride
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatBehaviourOverride

Resolves the behaviour key and applies it to a ped component in mode 1.

```lua
SetPedCombatBehaviourOverride(ped: Ped, behaviourKey: Hash): void
```

## Parameters

- `ped` (Ped): Ped affected by the command.
- `behaviourKey` (Hash): Requested behaviour key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatBehaviourOverride(PlayerPedId(), behaviourKey)
```
