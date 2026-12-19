---
name: SetPerscharSchedule
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# SetPerscharSchedule

Assigns a schedule to a persistent-character definition.

```lua
SetPerscharSchedule(characterHash: Hash, scheduleHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.
- `scheduleHash` (Hash): Identifier of the schedule to assign. Observed values include 0x00000000.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharSchedule(characterHash, scheduleHash)
```

See also: GetPerscharModelName, ResetPerscharSchedule
