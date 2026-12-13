---
name: Unnamed_15151
kind: native
category: STATS
status: experimental
confidence: probable
---

# Unnamed_15151

Checks the low state bit of a record selected by two codes. An absent registry or record gives false.

```lua
Unnamed_15151(groupCode: integer, entryId: integer): boolean
```

## Parameters

- `groupCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved. Observed values (881675234).
- `entryId` (integer): Identifier of the registry entry. Observed values (0xF13A1508, 0xB8672363, 9095474, 0xE37DF98C, 0xD51B5CC7, 0xD5005C95, 0xA3730F04, 0xDCAA0171, -2.62735e+06).

## Returns

Boolean. Checks the low state bit of a record selected by two codes.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15151` is a placeholder. An idea? Open an issue.
