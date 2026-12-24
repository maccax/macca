---
name: SetEntityLodDist
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityLodDist

Sets the entity's draw distance for level-of-detail selection.

```lua
SetEntityLodDist(entity: Entity, lodDistance: integer): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `lodDistance` (integer): Level-of-detail distance setting stored in an unsigned 16-bit field. Use 0 to 65535. Its distance scale is unconfirmed. Observed values (1000, 400).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityLodDist(PlayerPedId(), 1000)
```

See also: GetEntityLodDist
