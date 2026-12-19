---
name: ClearPedCombatStyleMod
kind: native
category: PED
status: stable
confidence: strong
---

# ClearPedCombatStyleMod

Clears a specific combat-style modifier.

```lua
ClearPedCombatStyleMod(ped: Ped, styleModHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `styleModHash` (Hash): Identifier of a combat-style modifier. Observed values include 0x64F125F6, 0x8DF59D30, 0xCD4C37E0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedCombatStyleMod(PlayerPedId(), styleModHash)
```

See also: SetPedCombatStyleMod, ClearPedCombatStyle, SetPedCombatStyle
