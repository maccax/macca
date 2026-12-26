---
name: DoesEventGroupDefinitionContainCode
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# DoesEventGroupDefinitionContainCode

Checks whether an item in the group definition has the specified code.

```lua
DoesEventGroupDefinitionContainCode(groupId: uint32, code: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `code` (uint32): Code stored on a definition item.

## Returns

True if an item in the group definition has the specified code.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEventGroupDefinitionContainCode(0, 0))
```
