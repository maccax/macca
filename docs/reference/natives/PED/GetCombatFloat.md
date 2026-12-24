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
- `combatIndex` (uint32): What to read, by its number: [numbers.md](../../numbers.md) says what 55 of them are.

## Returns

One floating-point combat parameter.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetCombatFloat(PlayerPedId(), 0))
```

See also: SetCombatFloat
