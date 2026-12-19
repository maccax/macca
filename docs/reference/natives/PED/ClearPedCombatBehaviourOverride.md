---
name: ClearPedCombatBehaviourOverride
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedCombatBehaviourOverride

Clears a ped component setting using selector 12.

```lua
ClearPedCombatBehaviourOverride(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped affected by the command.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedCombatBehaviourOverride(PlayerPedId())
```
