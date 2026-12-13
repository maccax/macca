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
- `kitHash` (Hash): Clothing kit name or hash available to this ped’s model.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(ped, kitHash)
    RemoveOutfitKitFromPed(ped, kitHash)
end
```

See also: RequestOutfitForPedFromKit, ReleaseOutfit
