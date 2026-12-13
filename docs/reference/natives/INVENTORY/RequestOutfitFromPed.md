---
name: RequestOutfitFromPed
kind: native
category: INVENTORY
status: requires-vm-setting
confidence: verified
---

# RequestOutfitFromPed

Requests an outfit for an existing ped.

```lua
RequestOutfitFromPed(ped: Ped, outfitHash: Hash, taskToken: uint32): int64
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `outfitHash` (Hash): Outfit name or hash supported by the character’s model.
- `taskToken` (uint32): Task token issued for the owning game script and request type.

## Returns

The task ID for preparing an outfit for the ped.

## Notes

Client only. Requires the game script VM setting and an active script VM. A completed outfit task supplies the binary outfit reference. The task ID alone cannot be used as that reference.

## Example

```lua
local function query(ped, outfitHash, taskToken)
    return RequestOutfitFromPed(ped, outfitHash, taskToken)
end
```

See also: GetEquippedOutfitForPed, RequestOutfitFromModel
