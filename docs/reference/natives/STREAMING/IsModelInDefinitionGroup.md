---
name: IsModelInDefinitionGroup
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsModelInDefinitionGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a group of definitions contains the model as a primary model or a variant.

```lua
IsModelInDefinitionGroup(groupKey: Hash, model: Model): boolean
```

## Parameters

- `groupKey` (Hash): Key of the group to search.
- `model` (Model): Full model identifier returned by GetEntityModel.

## Returns

Checks whether a group of definitions contains the model as a primary model or a variant.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: key of the group to search
print(IsModelInDefinitionGroup(groupKey, 'akane'))
```
