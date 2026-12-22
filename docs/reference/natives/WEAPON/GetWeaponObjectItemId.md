---
name: GetWeaponObjectItemId
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetWeaponObjectItemId

Reads the weapon code stored on the object or zero if absent.

```lua
GetWeaponObjectItemId(object: Entity): uint32
```

## Parameters

- `object` (Entity): Handle of an existing object.

## Returns

Reads the weapon code stored on the object or zero if absent.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeaponObjectItemId(PlayerPedId()))
```
