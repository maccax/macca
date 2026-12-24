---
name: SetEntityOnlyDamagedByRelationshipGroup
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityOnlyDamagedByRelationshipGroup

Restricts damage to one relationship group when enabled.

```lua
SetEntityOnlyDamagedByRelationshipGroup(entity: Entity, enabled: boolean, relationshipGroup: Hash): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `enabled` (boolean): True enables the behaviour described here. False clears it.
- `relationshipGroup` (Hash): 32-bit key of the relationship group acting as a damage source.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- only the police can hurt me
SetEntityOnlyDamagedByRelationshipGroup(PlayerPedId(), true, 'COP')
```
