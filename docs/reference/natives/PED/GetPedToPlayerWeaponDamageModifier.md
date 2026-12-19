---
name: GetPedToPlayerWeaponDamageModifier
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedToPlayerWeaponDamageModifier

Reads the modifier for weapon damage dealt by this ped to the player.

```lua
GetPedToPlayerWeaponDamageModifier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Modifier for weapon damage dealt by this ped to the player.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedToPlayerWeaponDamageModifier(PlayerPedId()))
```

See also: SetPedToPlayerWeaponDamageModifier
