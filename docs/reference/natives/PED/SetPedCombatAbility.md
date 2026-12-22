---
name: SetPedCombatAbility
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatAbility

Selects the ped's combat ability level.

```lua
SetPedCombatAbility(ped: Ped, abilityLevel: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `abilityLevel` (integer): Combat ability category. Observed values include 2.

## Returns

No return value.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetPedCombatAbility(PlayerPedId(), 0)
```

See also: DoesEntityExist, IsEntityAPed
