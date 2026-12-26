---
name: SetGroupIntParameter
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetGroupIntParameter

Stores a keyed 32-bit integer in a group's parameter table.

```lua
SetGroupIntParameter(groupId: integer, parameterKey: integer, value: integer): void
```

## Parameters

- `groupId` (integer): Identifier used to select the group.
- `parameterKey` (integer): Key identifying the parameter within its group.
- `value` (integer): Signed 32-bit integer in position 3. What exactly it is for is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGroupIntParameter(0, 0, 0)
```
