---
name: GetPedBodyParts
kind: function
category: PED
status: stable
confidence: strong
---

# GetPedBodyParts

Reads what a ped wears besides its clothes: hair and its colour, beard, eyebrows, face, skin tone. Put a haircut or a beard with SetPedClothes.

```lua
GetPedBodyParts(ped: Ped): table
```

## Parameters

- `ped` (Ped): The ped to read.

## Returns

A list of { kit, state, slot, name }, like GetPedClothes. Empty if they cannot be read.

## Notes

Client only. Most peds of the street come in one piece: their list can be empty. Blood, bruises, scars, body paint and the details of the skin have their own slots: blood_head, bruise_body, scars_head, bodyPaint_head, complexion_tired_head...

## Example

```lua
for _, piece in ipairs(GetPedBodyParts(PlayerPedId())) do
    if piece[3] == 'hair' then print(('my haircut: %x'):format(piece[1])) end
end
```

See also: GetPedClothes, SetPedClothes, GetClothesCatalog
