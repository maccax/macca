---
name: IsEventGroupActive
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# IsEventGroupActive

Checks whether the event group is active in the manager.

```lua
IsEventGroupActive(groupId: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.

## Returns

True if the manager lists the event group as active.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEventGroupActive(0))
```
