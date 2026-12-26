---
name: GetPerscharScheduleOverride
kind: native
category: PED
status: stable
confidence: strong
---

# GetPerscharScheduleOverride

Reads the override key associated with a persistent character's schedule. Returns zero if the record is missing.

```lua
GetPerscharScheduleOverride(characterHash: Hash): Hash
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

The persistent character's schedule override key, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharScheduleOverride(characterHash))
```
