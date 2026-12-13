---
name: SetPerscharSchedule
kind: native
category: PERSCHAR
status: experimental
confidence: probable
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

Experimental.

See also: GetPerscharModelName, ResetPerscharSchedule
