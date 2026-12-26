---
name: SetPerscharRequestToken
kind: native
category: MISC
status: experimental
confidence: strong
---

# SetPerscharRequestToken

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Assigns a request token to a persistent character entry. Rejects conflicting associations and returns whether it succeeded.

```lua
SetPerscharRequestToken(characterKey: Hash, requestId: integer, entryCode: uint32): boolean
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `requestId` (integer): Valid request token whose low sixteen bits differ from 65535.
- `entryCode` (uint32): Key of the entry to check.

## Returns

Assigns a request token to a persistent character entry. Rejects conflicting associations and returns whether it succeeded.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- requestId: valid request token whose low sixteen bits differ from 65535
-- entryCode: key of the entry to check
print(SetPerscharRequestToken(characterKey, requestId, entryCode))
```
