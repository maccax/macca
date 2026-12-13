---
name: SetEntityCanBeDamagedByRelationshipGroup
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityCanBeDamagedByRelationshipGroup

Changes whether the specified relationship group can damage the entity.

```lua
SetEntityCanBeDamagedByRelationshipGroup(entity: Entity, allowDamage: boolean, relationshipGroup: Hash): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `allowDamage` (boolean): True permits damage from the group. False installs a group exclusion.
- `relationshipGroup` (Hash): 32-bit key of the relationship group acting as a damage source.

## Returns

No return value.

## Notes

Experimental client call.
