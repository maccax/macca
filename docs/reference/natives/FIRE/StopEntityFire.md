---
name: StopEntityFire
kind: native
category: FIRE
status: stable
confidence: strong
---

# StopEntityFire

Requests that the fire attached to a world entity be extinguished.

```lua
StopEntityFire(entity: Entity, extinguishOption: boolean = false, otherEntityOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `extinguishOption` (boolean): Changes the flags applied when extinguishing the entity. false is observed. The visible effect of true is unconfirmed.
- `otherEntityOption` (boolean): Secondary extinguishing mode for non-character entities. Both values occur. Characters use their own extinguishing path.

## Returns

No return value.

## Notes

Client only. Observed option pairs are false/true and false/false. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopEntityFire(PlayerPedId(), true, true)
```

See also: IsEntityOnFire, StartEntityFire, IsEntityBeingDamagedByFire
