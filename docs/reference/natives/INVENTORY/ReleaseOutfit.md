---
name: ReleaseOutfit
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# ReleaseOutfit

Releases a prepared outfit reference after use.

```lua
ReleaseOutfit(outfitRef: bytes[16]): void
```

## Parameters

- `outfitRef` (bytes[16]): Binary reference obtained from a completed outfit request, up to 16 bytes. Keep its bytes intact.

## Returns

No return value.

## Notes

Client only. A completed outfit task supplies the binary outfit reference. The task ID alone cannot be used as that reference.

## Example

```lua
local function apply(outfitRef)
    ReleaseOutfit(outfitRef)
end
```

See also: RemoveOutfitKitFromPed, ApplyInventoryItemToPed
