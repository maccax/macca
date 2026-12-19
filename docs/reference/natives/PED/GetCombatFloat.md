---
name: GetCombatFloat
kind: native
category: PED
status: stable
confidence: verified
---

# GetCombatFloat

Reads one floating-point combat parameter.

```lua
GetCombatFloat(ped: Ped, combatIndex: uint32): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `combatIndex` (uint32): Combat parameter index, 0 through 84 inclusive.

## Returns

One floating-point combat parameter.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCombatFloat(PlayerPedId(), 0))
```

See also: SetCombatFloat
