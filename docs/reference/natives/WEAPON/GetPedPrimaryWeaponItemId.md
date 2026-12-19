---
name: GetPedPrimaryWeaponItemId
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetPedPrimaryWeaponItemId

Gets the primary weapon ID or a fallback ID.

```lua
GetPedPrimaryWeaponItemId(ped: Ped): (boolean, bytes[16])
```

## Parameters

- `ped` (Ped): Handle of the target ped. An observed input source supplies a ped.

## Returns

- `found` (boolean): Boolean. On failure it writes a fallback identifier and returns false.
- `itemId` (bytes[16]): Four-word weapon ID or fallback value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, itemId = GetPedPrimaryWeaponItemId(PlayerPedId())
print(found, itemId)
```
