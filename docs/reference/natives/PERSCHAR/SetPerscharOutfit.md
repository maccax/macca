---
name: SetPerscharOutfit
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharOutfit

Changes the outfit saved in a persistent-character record.

```lua
SetPerscharOutfit(characterHash: Hash, outfitHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Persistent story identity name or hash, such as "jason" or "lucia".
- `outfitHash` (Hash): Outfit name or hash supported by the character’s model.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function apply(outfitHash)
    SetPerscharOutfit(GetCurrentPlayerId(), outfitHash)
end
```

See also: ApplyInventoryItemToPed, GetPerscharOutfit
