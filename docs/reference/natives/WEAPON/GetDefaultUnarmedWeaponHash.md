---
name: GetDefaultUnarmedWeaponHash
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetDefaultUnarmedWeaponHash

Looks up the definition used when this character is unarmed.

```lua
GetDefaultUnarmedWeaponHash(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

Default unarmed weapon hash, or 0 if the lookup fails.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDefaultUnarmedWeaponHash(PlayerPedId()))
```

See also: GetPedCurrentHeldWeapon, IsWeaponValid
