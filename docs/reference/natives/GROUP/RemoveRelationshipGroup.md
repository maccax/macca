---
name: RemoveRelationshipGroup
kind: native
category: GROUP
status: stable
confidence: verified
---

# RemoveRelationshipGroup

Removes a relationship group created with AddRelationshipGroup. The game's own groups stay.

```lua
RemoveRelationshipGroup(groupHash: Hash): void
```

## Parameters

- `groupHash` (Hash): The name or the hash of a group you created.

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026: the group no longer exists, and the peds given to it afterwards keep their own.

## Example

```lua
RemoveRelationshipGroup('zombies')
```

See also: AddRelationshipGroup
