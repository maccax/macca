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

- `characterHash` (Hash): Persistent story identity name or hash, such as "jason" or "lucia".

## Returns

Persistent record handle, or 0 when unavailable.

## Notes

Client only. Story identity hashes and model hashes belong to different domains. Jason is 0x257E5BAC and Lucia is 0x2FE5AF54.

## Example

```lua
local record = QueryPerscharIndexFromHash(GetPartnerCharacterHash())
if record ~= 0 then print(GetPerscharPedIndex(record)) end
```

See also: GetPartnerCharacterPed, GetPerscharPedIndex
