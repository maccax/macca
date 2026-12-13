---
name: GetWeaponObjectModeId
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetWeaponObjectModeId

Retrieves a 32-bit key from a weapon object’s component. Missing objects or components yield zero.

```lua
GetWeaponObjectModeId(weaponObject: Entity): uint32
```

## Parameters

- `weaponObject` (Entity): Current world entity handle.

## Returns

A value of type uint32.

## Notes

The client has no matching result marker for this type.

See also: GetAmmoInPedWeaponFromGuid
