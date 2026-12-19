---
name: ResetPerscharSchedule
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ResetPerscharSchedule

Resets the persistent character's schedule.

```lua
ResetPerscharSchedule(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPerscharSchedule(characterHash)
```

See also: GetPerscharModelName, SetPerscharSchedule
