---
name: DoesEventGroupDefinitionContainCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# DoesEventGroupDefinitionContainCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an item in the group definition has the specified code.

```lua
DoesEventGroupDefinitionContainCode(groupId: uint32, code: uint32): boolean
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `code` (uint32): Code stored on a definition item.

## Returns

Checks whether an item in the group definition has the specified code.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- code: code stored on a definition item
print(DoesEventGroupDefinitionContainCode(groupId, code))
```
