---
name: SetPedOutfit
kind: function
category: PED
status: stable
confidence: probable
---

# SetPedOutfit

Puts an outfit on a ped. A ped made by CreatePed stays invisible until it wears one: call SetPedOutfit(ped) right after.

```lua
SetPedOutfit(ped: Ped, outfit?: Hash): void
```

## Parameters

- `ped` (Ped): The ped to dress.
- `outfit` (Hash): Optional outfit code, as GetEquippedOutfitForPed returns it. Without it, the outfit the ped already has is put on for real.

## Returns

No return value.

## Notes

Client only. It goes through a task of the game over a few frames: the function returns at once, and a failure is printed to the console.

## Example

```lua
local ped = CreatePed(4, 'player_story000_00', -6723.4, 2208.4, 18.6, 140.0, false, false)
SetPedOutfit(ped)
```

See also: GetEquippedOutfitForPed, CreatePed
