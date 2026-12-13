---
name: ResetPerscharSchedule
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# ResetPerscharSchedule

Resets the persistent character’s schedule.

```lua
ResetPerscharSchedule(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Identity of a persistent-character definition. GetPerscharInfoHash reads it from a record.

## Returns

No return value.

## Notes

Client only.

See also: GetPerscharModelName, SetPerscharSchedule
