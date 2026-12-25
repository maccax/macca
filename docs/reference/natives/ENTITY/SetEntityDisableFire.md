---
name: SetEntityDisableFire
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityDisableFire

Changes fire suppression for the entity.

```lua
SetEntityDisableFire(entity: Entity, disabled: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: it does not put out a ped already on fire, which still burns 6.5 s later. What it does before was read in the game, not tried on its own.

## Example

```lua
SetEntityDisableFire(PlayerPedId(), true)
```

See also: SetEntityProofs, StartEntityFire
