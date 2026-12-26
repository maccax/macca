---
name: GetPerscharEntryKeys
kind: native
category: TASK
status: stable
confidence: strong
---

# GetPerscharEntryKeys

Builds a managed collection of keys associated with a persistent character. Their exact role is unknown.

```lua
GetPerscharEntryKeys(characterHash: Hash): int64
```

## Parameters

- `characterHash` (Hash): Persistent character definition key.

## Returns

64-bit result. Its meaning is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharEntryKeys(characterHash))
```
