---
name: ApplyInventoryItemToPed
kind: native
category: PED
status: stable
confidence: verified
---

# ApplyInventoryItemToPed

Applies a prepared outfit or clothing part to the ped.

```lua
ApplyInventoryItemToPed(ped: Ped, outfitRef: bytes[16], isPart: boolean): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `outfitRef` (bytes[16]): Binary reference obtained from a completed outfit request, up to 16 bytes. Keep its bytes intact.
- `isPart` (boolean): true for a clothing part, false for a complete outfit.

## Returns

true if the prepared outfit or clothing part was applied, otherwise false.

## Notes

Client only. A completed outfit task supplies the binary outfit reference. The task ID alone cannot be used as that reference.

## Example

```lua
local function wearPart(ped, outfitRef)
    local applied = ApplyInventoryItemToPed(ped, outfitRef, true)
    ReleaseOutfit(outfitRef)
    return applied
end
```

See also: ReleaseOutfit, SetPerscharOutfit
