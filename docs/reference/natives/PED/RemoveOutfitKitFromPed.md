---
name: RemoveOutfitKitFromPed
kind: native
category: PED
status: stable
confidence: verified
---

# RemoveOutfitKitFromPed

Removes the named clothing kit from the ped.

```lua
RemoveOutfitKitFromPed(ped: Ped, kitHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `kitHash` (Hash): Clothing kit name or hash available to this ped's model.

## Returns

No return value.

## Notes

Client only. Works for clothes, beard, make-up and tattoos read by GetPedClothes and GetPedBodyParts. Never remove the face or the skin. A piece that SetPedClothes was still bringing does not come. Pieces removed in the same frame leave together, and GetPedClothes still lists them for a moment. What SetPedClothes puts next waits for them to be gone.

## Example

```lua
-- Shave the player.
for _, piece in ipairs(GetPedBodyParts(PlayerPedId())) do
    if piece[3] == 'beard' then RemoveOutfitKitFromPed(PlayerPedId(), piece[1]) end
end
```

See also: GetPedClothes, GetPedBodyParts, SetPedClothes, ReleaseOutfit
