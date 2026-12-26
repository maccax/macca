---
name: GetPerscharSchedule
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetPerscharSchedule

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
