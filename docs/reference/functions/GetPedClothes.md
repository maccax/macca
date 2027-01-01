---
name: GetPedClothes
kind: function
category: PED
status: stable
confidence: strong
---

# GetPedClothes

Reads the clothing pieces a ped wears. Jason and Lucia are dressed by pieces, not by a whole outfit: copy them with SetPedClothes.

```lua
GetPedClothes(ped: Ped): table
```

## Parameters

- `ped` (Ped): The ped to read.

## Returns

The clothing pieces the ped wears, jewels and boots included: a list of { kit, state, slot, name }: two 32-bit codes, the name of the slot, as in GetClothesSlots, then the name of the piece, which SetPedClothes takes. The name is missing when we do not know it. Empty if they cannot be read.

## Notes

Client only. For anyone, not only Jason and Lucia: 28 outfits read out of 28 (25/12/2026). Hair, beard, face and skin are read by GetPedBodyParts.

## Example

```lua
for _, piece in ipairs(GetPedClothes(PlayerPedId())) do
    print(piece[3], piece[4] or ('unknown, kit %x'):format(piece[1]))
end
```

See also: SetPedClothes, GetPedBodyParts, GetClothesCatalog
