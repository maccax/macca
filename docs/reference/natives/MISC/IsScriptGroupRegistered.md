---
name: IsScriptGroupRegistered
kind: native
category: MISC
status: stable
confidence: strong
---

# IsScriptGroupRegistered

Checks whether the group appears in the registered group list.

```lua
IsScriptGroupRegistered(groupId: integer): boolean
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

True if the group appears in the list of registered groups.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptGroupRegistered(0))
```
