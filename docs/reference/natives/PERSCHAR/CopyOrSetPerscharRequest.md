---
name: CopyOrSetPerscharRequest
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# CopyOrSetPerscharRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies code pairs into the persistent character's request or assigns the supplied token to its entry.

```lua
CopyOrSetPerscharRequest(characterKey: Hash, requestId: integer, entryCode: uint32): boolean
```

## Parameters

- `characterKey` (Hash): Persistent character hash.
- `requestId` (integer): Valid request token whose low sixteen bits differ from 65535.
- `entryCode` (uint32): Key of the entry to check.

## Returns

Copies code pairs into the persistent character's request or assigns the supplied token to its entry.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterKey: persistent character hash
-- requestId: valid request token whose low sixteen bits differ from 65535
-- entryCode: key of the entry to check
print(CopyOrSetPerscharRequest(characterKey, requestId, entryCode))
```
