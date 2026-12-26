---
name: IsEventGroupActivationBlocked
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# IsEventGroupActivationBlocked

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the record blocks activation. Also returns false for a missing group.

```lua
IsEventGroupActivationBlocked(groupId: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

Checks whether the record blocks activation. Also returns false for a missing group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(IsEventGroupActivationBlocked(groupId))
```
