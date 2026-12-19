---
name: GetPerscharRequestToken
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetPerscharRequestToken

Looks up the token for a persistent character entry. A missing entry yields the fallback value.

```lua
GetPerscharRequestToken(characterCode: Hash, entryCode: uint32): uint32
```

## Parameters

- `characterCode` (Hash): Code used to select the persistent-character entry.
- `entryCode` (uint32): Key of the entry in the selected collection.

## Returns

uint32 value.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.
