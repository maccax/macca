---
name: IsEventGroupFlagSet
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# IsEventGroupFlagSet

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests a current group flag without merging in the definition flags.

```lua
IsEventGroupFlagSet(groupId: uint32, flagIndex: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `flagIndex` (uint32): Flag position within the first word, from 0 to 31.

## Returns

Tests a current group flag without merging in the definition flags.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- flagIndex: flag position within the first word, from 0 to 31
print(IsEventGroupFlagSet(groupId, flagIndex))
```
