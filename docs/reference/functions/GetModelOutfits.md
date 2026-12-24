---
name: GetModelOutfits
kind: function
category: PED
status: stable
confidence: verified
---

# GetModelOutfits

Lists the outfits a character can wear. Give any of them to SetPedOutfit.

```lua
GetModelOutfits(model: Hash): (string | integer)[]
```

## Parameters

- `model` (Hash): A character or animal model, its name or its hash.

## Returns

Array starting at 1, in the order of the game: the name of each outfit ("outfit_01"), or its hash (signed 32-bit) when the name is unknown. Empty for a model the list does not know.

## Notes

Client and server. Most passers-by have ten to forty outfits; a player character has more than two hundred. The pieces of clothing worn one by one are something else: see GetClothesCatalog.

## Example

```lua
local guard = CreatePed(4, 's_m_x_mc_policehelicopter_00', GetEntityCoords(PlayerPedId()) + vector3(2.0, 0.0, 0.0), 0.0)
local outfits = GetModelOutfits(GetEntityModel(guard))
SetPedOutfit(guard, outfits[math.random(#outfits)])
```

See also: SetPedOutfit, GetEquippedOutfitForPed, GetModelCatalog, GetClothesCatalog
