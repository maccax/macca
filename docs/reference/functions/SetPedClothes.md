---
name: SetPedClothes
kind: function
category: PED
status: stable
confidence: strong
---

# SetPedClothes

Puts clothing pieces on a ped, one by one. To dress a ped made by CreatePed like the player: SetPedClothes(ped, GetPedClothes(PlayerPedId())).

```lua
SetPedClothes(ped: Ped, pieces: table): void
```

## Parameters

- `ped` (Ped): The ped to dress.
- `pieces` (table): A list of { kit, variant }, as GetPedClothes returns it.

## Returns

No return value.

## Notes

Client only. Each piece goes through a task of the game over a few frames: the function returns at once, and a failure is printed to the console. A piece fits the model it was read from. Seen in game: the two main characters made by CreatePed, dressed with the pieces read on the player.

## Example

```lua
local ped = CreatePed(4, GetEntityModel(PlayerPedId()), -6723.4, 2208.4, 18.6, 140.0, false, false)
SetPedClothes(ped, GetPedClothes(PlayerPedId()))
```

See also: GetPedClothes, SetPedOutfit
