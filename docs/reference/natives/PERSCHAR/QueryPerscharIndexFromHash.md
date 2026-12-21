---
name: QueryPerscharIndexFromHash
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# QueryPerscharIndexFromHash

Looks up a persistent character by story identity.

```lua
QueryPerscharIndexFromHash(characterHash: Hash): Perschar
```

## Parameters

- `characterHash` (Hash): Persistent story identity name or hash, such as 0x257E5BAC or 0x2FE5AF54, the two main characters.

## Returns

Persistent record handle, or 0 when unavailable.

## Notes

Client only. Story identity hashes and model hashes belong to different domains. The two main characters are 0x257E5BAC and 0x2FE5AF54.

## Example

```lua
local record = QueryPerscharIndexFromHash(GetPartnerCharacterHash())
if record ~= 0 then print(GetPerscharPedIndex(record)) end
```

See also: GetPartnerCharacterPed, GetPerscharPedIndex
