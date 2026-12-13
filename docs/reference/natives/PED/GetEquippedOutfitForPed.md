---
name: GetEquippedOutfitForPed
kind: native
category: PED
status: stable
confidence: verified
---

# GetEquippedOutfitForPed

Returns the hash of the outfit the ped is wearing.

```lua
GetEquippedOutfitForPed(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The hash of the outfit the ped is wearing.

## Notes

Client only.

## Example

```lua
print(GetEquippedOutfitForPed(PlayerPedId()))
```

See also: GetPerscharOutfit, RequestOutfitFromPed
