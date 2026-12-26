---
name: Unnamed_14721
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_14721

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates an audio group parameter from a counted array of typed values, including integers and localized text. An unsupported value can prevent the update.

```lua
Unnamed_14721(groupId: integer, parameterKey: integer, values: input pointer): void
```

## Parameters

- `groupId` (integer): Identifier used to select the group.
- `parameterKey` (integer): Key identifying the parameter within its group.
- `values` (input pointer): Counted array of managed values to assign to the parameter. The observed memory access extends at least 20 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14721` is a placeholder. An idea? Open an issue.
