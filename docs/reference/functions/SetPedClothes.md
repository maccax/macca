---
name: SetPedClothes
kind: function
category: PED
status: stable
confidence: strong
---

# SetPedClothes

Puts pieces on a ped: clothes, haircut, beard, colours. A piece takes the place of the one in the same slot. To dress a ped made by CreatePed like the player: SetPedClothes(ped, GetPedClothes(PlayerPedId())).

```lua
SetPedClothes(ped: Ped, pieces: table): void
```

## Parameters

- `ped` (Ped): The ped to dress.
- `pieces` (table): A list. Each piece is a name ("tie_front_shrug_black_crochet": the piece, then its colour, in English) or { kit, state }, from GetPedClothes, GetPedBodyParts or GetClothesCatalog. Both can be mixed. A name alone, without a list, works too.

## Returns

No return value.

## Notes

Client only. The same name is good for a man and a woman when the game has both; the console says when no piece has a name. Each piece goes through a task of the game over a few frames, four at a time: the function returns at once, and a failure is printed to the console, a piece that does not exist as well as one without this state. After five seconds it also names a piece that the game accepted and left out: a pattern, which is only worn through its variants. GetClothesCatalog gives none of those. A piece that the game only keeps with some of its characters is brought the first time it is asked for, in less than a second, and then stays. In a given slot the last piece asked for wins, even when an earlier one was still on its way. A piece looks right on the body it was made for: a man's haircut does not fit a woman. RemoveOutfitKitFromPed takes a piece off. The other players see the change. Seen in game: clothes, haircuts and beards on Jason and Lucia. A ped keeps 22 added pieces, on top of the ones it was made with: what it already wears is left out, the most visible goes first, and the console names the rest. A piece in the place of an added one costs nothing; RemoveOutfitKitFromPed gives a place back.

## Example

```lua
-- By name: the version made for this ped is taken, a man's or a woman's.
SetPedClothes(PlayerPedId(), { 'tie_front_shrug_black_crochet', 'hair_color_jet_black' })
-- Someone else dressed like the player.
local function likeMe(ped)
    SetPedClothes(ped, GetPedClothes(PlayerPedId()))
end
```

See also: GetPedClothes, GetPedBodyParts, GetClothesCatalog, RemoveOutfitKitFromPed, SetPedOutfit
