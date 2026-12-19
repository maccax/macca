---
name: GetPerscharRequestToken
kind: native
category: PERSCHAR
status: stable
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

Client only. The client has no matching result marker. This call discards the result. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharRequestToken(characterCode, 0))
```
