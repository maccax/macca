---
name: GetPedPrimaryWeaponItemId
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetPedPrimaryWeaponItemId

Writes the primary weapon’s inventory identifier as four 32-bit words. On failure it writes a fallback identifier and returns false.

```lua
GetPedPrimaryWeaponItemId(ped: Ped, itemId: output pointer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped. An observed input source supplies a ped.
- `itemId` (output pointer): Writable output storage in position 2. Its exact role is unresolved.

## Returns

Boolean. On failure it writes a fallback identifier and returns false.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.
