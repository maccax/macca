---
name: DoesScriptEventGroupContainEntry
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# DoesScriptEventGroupContainEntry

Tests whether the supplied entry key occurs in the specified group's list.

```lua
DoesScriptEventGroupContainEntry(groupKey: Hash, entryKey: uint32): boolean
```

## Parameters

- `groupKey` (Hash): Group key to look up.
- `entryKey` (uint32): Entry key to find in the group.

## Returns

Boolean result of the test.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptEventGroupContainEntry(groupKey, 0))
```
