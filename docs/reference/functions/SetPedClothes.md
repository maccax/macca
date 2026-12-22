---
name: SetPedClothes
kind: function
category: PED
status: stable
confidence: strong
---

# SetPedClothes

Puts pieces on a ped, one by one: clothes, haircut, beard, colours. A piece takes the place of the one in the same slot. To dress a ped made by CreatePed like the player: SetPedClothes(ped, GetPedClothes(PlayerPedId())).

```lua
SetPedClothes(ped: Ped, pieces: table): void
```

## Parameters

- `ped` (Ped): The ped to dress.
- `pieces` (table): A list of { kit, state }, from GetPedClothes, GetPedBodyParts or GetClothesCatalog.

## Returns

No return value.

## Notes

Client only. Each piece goes through a task of the game over a few frames: the function returns at once, and a failure is printed to the console. A piece fits the body it was made for: a man's haircut does not fit a woman. RemoveOutfitKitFromPed takes a piece off. The other players see the change. Seen in game: clothes, haircuts and beards on the two main characters. A ped keeps 22 added pieces, on top of the ones it was made with: what it already wears is left out, the most visible goes first, and the console names the rest. A piece in the place of an added one costs nothing; RemoveOutfitKitFromPed gives a place back.

## Example

```lua
-- A haircut of the game, taken at random among those made for a woman.
local cuts = {}
for _, piece in ipairs(GetClothesCatalog('hair')) do
    if piece.gender == 'female' then cuts[#cuts + 1] = piece end
end
local cut = cuts[math.random(#cuts)]
SetPedClothes(PlayerPedId(), { { cut.kits[1], cut.state } })
```

See also: GetPedClothes, GetPedBodyParts, GetClothesCatalog, RemoveOutfitKitFromPed, SetPedOutfit
