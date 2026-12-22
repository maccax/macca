---
name: GetClothesSlots
kind: function
category: PED
status: stable
confidence: strong
---

# GetClothesSlots

Lists the places of the body where the game puts a piece (clothes, haircut, colour, makeup, tattoo), under its own names.

```lua
GetClothesSlots(): string[]
```

## Returns

The names of the slots, indexed from 1: hair, hairColor, beard, makeupLipstick, tattooArmUprLt, hats, tShirts, shoes...

## Notes

Client and server. GetPedClothes and GetPedBodyParts give the same names. In a tattoo slot, Lt and Rt are the left and right sides, Upr and Lwr the upper and lower parts.

## Example

```lua
for _, slot in ipairs(GetClothesSlots()) do
    print(slot, #GetClothesCatalog(slot))
end
```

See also: GetClothesCatalog, GetPedClothes
