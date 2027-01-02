---
name: GetClothesCatalog
kind: function
category: PED
status: stable
confidence: strong
---

# GetClothesCatalog

Lists the pieces of the game for one slot: what a clothes shop or a hairdresser offers.

```lua
GetClothesCatalog(slot: string): ClothesEntry[]
```

## Parameters

- `slot` (string): A name of GetClothesSlots, ignoring case.

## Returns

Array starting at 1. Each entry has model (its name in the game, empty when it has none), color (for a haircut or a hair colour: black, brunette, blonde, grey, bleached or dyed; empty when the game does not say), gender (male, female, or empty when it is for everyone or unknown), state (the second code to give SetPedClothes), kits (the first code: one per colour, pattern or level) and names (the name of each kit, in the same order, for SetPedClothes; empty when it has none).

## Notes

Client and server. An unknown slot raises a Lua error. The colour of the hair comes with the haircut: the same model has an entry per colour. For a build, the kits go from the least to the most: bodyShapeWeight has 21 (the 11th is the usual one), bodyShapeMuscle 11 (the first is the usual one). Every piece of the list can be put on: the clothes of Jason and Lucia, and those of the characters of the street. What the game hides under the clothes is left out.

## Example

```lua
local entry = GetClothesCatalog('beard')[1]
print(entry.model, entry.gender, #entry.kits, entry.names[1])
SetPedClothes(PlayerPedId(), { { entry.kits[1], entry.state } })
```

See also: GetClothesSlots, SetPedClothes
