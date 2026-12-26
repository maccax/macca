---
name: IsEventGroupFlagSet
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# IsEventGroupFlagSet

Tests a current group flag without merging in the definition flags.

```lua
IsEventGroupFlagSet(groupId: uint32, flagIndex: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `flagIndex` (uint32): Flag position within the first word, from 0 to 31.

## Returns

True if the flag is set on the current group, ignoring definition flags.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEventGroupFlagSet(0, 0))
```
