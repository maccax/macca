---
name: GetSelectedPedWeapon
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GetSelectedPedWeapon

Gives the weapon a ped holds.

```lua
GetSelectedPedWeapon(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): The ped.

## Returns

The weapon in hand, or the unarmed one.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if GetSelectedPedWeapon(PlayerPedId()) ~= GetDefaultUnarmedWeaponHash() then print("armed") end
```

See also: GetCurrentPedWeapon, SetCurrentPedWeapon
