---
name: PlaceEntityOnGroundProperly
kind: native
category: ENTITY
status: stable
confidence: probable
---

# PlaceEntityOnGroundProperly

Attempts to place the entity on the ground beneath it.

```lua
PlaceEntityOnGroundProperly(entity: Entity, groundOption: boolean = false): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `groundOption` (boolean): Ground placement switch. The independent effect is unconfirmed. Observed values (0).

## Returns

True if the placement succeeds.

## Notes

Client only. Seen in game on 18/12/2026: characters stand on the ground.

## Example

```lua
PlaceEntityOnGroundProperly(ped, true)
```

See also: SetEntityCoordsAndHeadingNoOffset, SetEntityInvincible
