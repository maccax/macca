---
name: Unnamed_13823
kind: native
category: LAW
status: experimental
confidence: strong
---

# Unnamed_13823

Returns a value related to a law enforcement search. Options select a set and either a variant or a shared value.

```lua
Unnamed_13823(profileId: integer, alternate: boolean, secondSet: boolean, override: boolean): number
```

## Parameters

- `profileId` (integer): Search record ID.
- `alternate` (boolean): Selects a variant within the series except in override mode.
- `secondSet` (boolean): Selects one of two value sets.
- `override` (boolean): Forces a value shared by both variants of the selected set.

## Returns

Single-precision number.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_13823` is a placeholder. An idea? Open an issue.
