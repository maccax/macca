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

The clothing pieces the ped wears, in the game's order: a list of { kit, state, slot }: two 32-bit codes, then the name of the slot, as in GetClothesSlots. Empty if they cannot be read.

## Notes

Client only. Hair, beard, face and skin are read by GetPedBodyParts.

## Example

```lua
for _, piece in ipairs(GetPedClothes(PlayerPedId())) do
    print(('%s: kit %x, state %x'):format(piece[3], piece[1], piece[2]))
end
```

See also: SetPedClothes, GetPedBodyParts, GetClothesCatalog
