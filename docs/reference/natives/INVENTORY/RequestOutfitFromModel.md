---
name: RequestOutfitFromModel
kind: native
category: INVENTORY
status: requires-vm-setting
confidence: verified
---

# RequestOutfitFromModel

Requests an outfit for a specific model identity.

```lua
RequestOutfitFromModel(modelData: bytes[8], outfitHash: Hash, taskToken: uint32): int64
```

## Parameters

- `modelData` (bytes[8]): Exactly preserve the model identifier as eight little-endian bytes.
- `outfitHash` (Hash): Outfit name or hash supported by the character’s model.
- `taskToken` (uint32): Task token issued for the owning game script and request type.

## Returns

The task ID for preparing an outfit for a model.

## Notes

Client only. Requires the game script VM setting and an active script VM. A completed outfit task supplies the binary outfit reference. The task ID alone cannot be used as that reference.

## Example

```lua
local function query(modelData, outfitHash, taskToken)
    return RequestOutfitFromModel(modelData, outfitHash, taskToken)
end
```

See also: RequestOutfitFromPed, RequestOutfitForPedFromKit
