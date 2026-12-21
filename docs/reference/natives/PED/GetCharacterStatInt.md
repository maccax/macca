---
name: GetCharacterStatInt
kind: native
category: PED
status: stable
confidence: strong
---

# GetCharacterStatInt

Returns the protagonist's integer statistic, or 0 if unavailable.

```lua
GetCharacterStatInt(characterHash: Hash, statIndex: integer): integer
```

## Parameters

- `characterHash` (Hash): Persistent story identity name or hash, such as 0x257E5BAC or 0x2FE5AF54, the two main characters.
- `statIndex` (integer): Protagonist statistic index. 14 selects weight and 29 muscle, both expressed as percentages.

## Returns

The protagonist's integer statistic, or 0 if unavailable.

## Notes

Client only. Weight and muscle readings use a 0-100 scale. Other statistic IDs may use different units.

## Example

```lua
print(GetCharacterStatInt(GetCurrentPlayerId(), 14))
```

See also: GetCurrentPlayerId, GetPlayerPerscharInfoHash
