---
name: RequestOutfitForPedFromKit
kind: native
category: INVENTORY
status: requires-vm-setting
confidence: verified
---

# RequestOutfitForPedFromKit

Requests a clothing kit variant for the ped.

```lua
RequestOutfitForPedFromKit(ped: Ped, kitHash: Hash, variantHash: Hash, taskToken: uint32): int64
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `kitHash` (Hash): Clothing kit name or hash available to this ped's model.
- `variantHash` (Hash): Variant name or hash compatible with the selected clothing kit and model.
- `taskToken` (uint32): Task token issued for the owning game script and request type.

## Returns

The task ID for preparing the requested kit and variant.

## Notes

Client only. Requires the game script VM setting and an active script VM. A completed outfit task supplies the binary outfit reference. The task ID alone cannot be used as that reference.

## Example

```lua
local function query(ped, kitHash, variantHash, taskToken)
    return RequestOutfitForPedFromKit(ped, kitHash, variantHash, taskToken)
end
```

See also: RequestOutfitFromModel, RemoveOutfitKitFromPed
