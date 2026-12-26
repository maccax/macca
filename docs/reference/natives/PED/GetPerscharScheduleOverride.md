---
name: GetPerscharScheduleOverride
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPerscharScheduleOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
