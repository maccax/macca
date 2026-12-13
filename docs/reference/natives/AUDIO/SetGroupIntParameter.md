---
name: SetGroupIntParameter
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetGroupIntParameter

Stores a keyed 32-bit integer in a group’s parameter table.

```lua
SetGroupIntParameter(groupId: integer, parameterKey: integer, value: integer): void
```

## Parameters

- `groupId` (integer): Identifier used to select the group.
- `parameterKey` (integer): Key identifying the parameter within its group.
- `value` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.

## Returns

No return value.

## Notes

Experimental client call.
