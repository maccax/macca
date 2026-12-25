---
name: GetPerscharSchedule
kind: native
category: PERSCHAR
status: experimental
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

Reads the persistent character's schedule key, falling back to the available schedule.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
print(GetPerscharSchedule(characterHash))
```
