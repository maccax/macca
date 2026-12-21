---
name: GetPerscharOutfit
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharOutfit

Returns the outfit hash stored for the persistent story character.

```lua
GetPerscharOutfit(characterHash: Hash): Hash
```

## Parameters

- `characterHash` (Hash): Persistent story identity name or hash, such as 0x257E5BAC or 0x2FE5AF54, the two main characters.

## Returns

The outfit hash stored for the persistent story character.

## Notes

Client only.

## Example

```lua
print(GetPerscharOutfit(GetCurrentPlayerId()))
```

See also: SetPerscharOutfit, GetEquippedOutfitForPed
