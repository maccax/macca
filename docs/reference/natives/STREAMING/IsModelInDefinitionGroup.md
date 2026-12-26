---
name: IsModelInDefinitionGroup
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelInDefinitionGroup

Checks whether a group of definitions contains the model as a primary model or a variant.

```lua
IsModelInDefinitionGroup(groupKey: Hash, model: Model): boolean
```

## Parameters

- `groupKey` (Hash): Key of the group to search.
- `model` (Model): Full model identifier returned by GetEntityModel.

## Returns

True if the group includes the model as a primary model or variant.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelInDefinitionGroup(groupKey, 'akane'))
```
