---
name: GetWeaponObjectModeId
kind: native
category: WEAPON
status: stable
confidence: probable
---

# GetWeaponObjectModeId

Returns a 32-bit key from a weapon object, or zero if the object or component is missing.

```lua
GetWeaponObjectModeId(weaponObject: Entity): uint32
```

## Parameters

- `weaponObject` (Entity): Live weapon object whose component is queried.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeaponObjectModeId(PlayerPedId()))
```

See also: GetAmmoInPedWeaponFromGuid
