---
name: GetPerscharScheduleOverride
kind: native
category: PED
status: experimental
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

Reads the override key associated with a persistent character's schedule. Returns zero if the record is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- characterHash: persistent character key
print(GetPerscharScheduleOverride(characterHash))
```
