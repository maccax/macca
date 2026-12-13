---
name: SetEntityAsMissionEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityAsMissionEntity

Assigns the entity to the current mission script.

```lua
SetEntityAsMissionEntity(entity: Entity, hostOption: boolean, takeOwnership: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `hostOption` (boolean): Mission ownership option forwarded when an existing claim is reassigned. Its effect on each host type is unconfirmed. Observed values (1, 0).
- `takeOwnership` (boolean): Allows the transfer branch when another script holds the existing claim. Observed values (1, 0).

## Returns

No return value.

## Notes

Experimental client call.

See also: DoesThreadOwnThisEntity, IsEntityAMissionEntity, HasAnimEventFired
