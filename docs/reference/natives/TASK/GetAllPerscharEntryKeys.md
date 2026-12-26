---
name: GetAllPerscharEntryKeys
kind: native
category: TASK
status: stable
confidence: strong
---

# GetAllPerscharEntryKeys

Returns a managed list of entry keys for eligible persistent characters without filtering by character.

```lua
GetAllPerscharEntryKeys(): int64
```

## Returns

A managed list of entry keys for all eligible persistent characters.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAllPerscharEntryKeys())
```
