---
name: GetPedClothes
kind: function
category: PED
status: stable
confidence: strong
---

# GetPedClothes

Reads the clothing pieces a ped wears. The main characters are dressed by pieces, not by a whole outfit: copy them with SetPedClothes.

```lua
GetPedClothes(ped: Ped): table
```

## Parameters

- `ped` (Ped): The ped to read.

## Returns

The clothing pieces the ped wears, in the game's order: a list of { kit, variant } (two 32-bit codes each). Empty if they cannot be read.

## Notes

Client only. Body parts (hair, skin) come from the model and are not listed.

## Example

```lua
for _, piece in ipairs(GetPedClothes(PlayerPedId())) do
    print(('kit %x, variant %x'):format(piece[1], piece[2]))
end
```

See also: SetPedClothes, SetPedOutfit
