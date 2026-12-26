---
name: ReleasePerscharRequestByKey
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# ReleasePerscharRequestByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases a persistent character request by key and code. Writes the lookup context even on failure.

```lua
ReleasePerscharRequestByKey(characterHash: Hash, entryCode: uint32): (boolean, uint32)
```

## Parameters

- `characterHash` (Hash): Persistent character key.
- `entryCode` (uint32): Persistent character entry code.

## Returns

- `result` (boolean): Releases a persistent character request by key and code. Writes the lookup context even on failure.
- `contextOut` (uint32): Receives the context value used for lookup.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
-- entryCode: persistent character entry code
print(ReleasePerscharRequestByKey(characterHash, entryCode))
```
