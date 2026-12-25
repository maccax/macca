---
name: IsScriptGroupRegistered
kind: native
category: MISC
status: experimental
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

Checks whether the group appears in the registered group list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(IsScriptGroupRegistered(groupId))
```
