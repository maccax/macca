---
name: RemoveRelationshipGroup
kind: native
category: PED
status: stable
confidence: strong
---

# RemoveRelationshipGroup

Removes a named relationship group.

```lua
RemoveRelationshipGroup(groupHash: Hash): void
```

## Parameters

- `groupHash` (Hash): Identifier of a relationship group.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveRelationshipGroup(groupHash)
```
