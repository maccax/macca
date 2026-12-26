---
name: SetPerscharRequestToken
kind: native
category: MISC
status: stable
confidence: strong
---

# SetPerscharRequestToken

Assigns a request token to a persistent character entry. Rejects conflicting associations and returns whether it succeeded.

```lua
SetPerscharRequestToken(characterKey: Hash, requestId: integer, entryCode: uint32): boolean
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `requestId` (integer): Valid request token whose low sixteen bits differ from 65535.
- `entryCode` (uint32): Key of the entry to check.

## Returns

True if the token was assigned to the persistent character without a conflicting association.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetPerscharRequestToken(characterKey, 0, 0))
```
