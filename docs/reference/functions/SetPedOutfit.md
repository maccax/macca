---
name: SetPedOutfit
kind: function
category: PED
status: stable
confidence: verified
---

# SetPedOutfit

Puts an outfit on a ped. A ped made by CreatePed stays invisible until it wears one: call SetPedOutfit(ped) right after.

```lua
SetPedOutfit(ped: Ped, outfit?: Hash): void
```

## Parameters

- `ped` (Ped): The ped to dress.
- `outfit` (Hash): Optional: the name of an outfit of this ped's model, e.g. "outfit_02", or the code GetEquippedOutfitForPed returns. Without it, the outfit the ped already has is put on for real.

## Returns

No return value.

## Notes

Client only. It goes through a task of the game over a few frames: the function returns at once, and a failure is printed to the console. An ordinary ped has outfit_01, outfit_02 and so on; every model has its own list. Right after CreatePed the game sometimes loses the request (6 times out of 32, seen in game on 23/12/2026): it is asked again until the ped wears the outfit, for three seconds at most. It replaces everything the ped wears: pieces SetPedClothes was still bringing no longer come, and the ones asked for after it go over it, in order.

## Example

```lua
local guard = CreatePed(4, 'a_m_x_aa_criminalcity_casual_mixed_mid_00', GetEntityCoords(PlayerPedId()) + vector3(2.0, 0.0, 0.0), 0.0)
SetPedOutfit(guard, 'outfit_02')
```

See also: GetEquippedOutfitForPed, CreatePed, GetModelOutfits, SetPedClothes
