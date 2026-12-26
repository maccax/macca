---
name: GetPerscharSchedule
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# GetPerscharSchedule

Reads the persistent character's schedule key, falling back to the available schedule.

```lua
GetPerscharSchedule(characterHash: Hash): Hash
```

## Parameters

- `characterHash` (Hash): Persistent character key.

## Returns

The persistent character's schedule key, or the available schedule's key as a fallback.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPerscharSchedule(characterHash))
```
