---
name: StopEntityFire
kind: native
category: FIRE
status: experimental
confidence: strong
---

# StopEntityFire

Requests that the fire attached to a world entity be extinguished.

```lua
StopEntityFire(entity: Entity, extinguishOption: boolean, otherEntityOption: boolean): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `extinguishOption` (boolean): Changes the flags applied when extinguishing the entity. false is observed. The visible effect of true is unconfirmed.
- `otherEntityOption` (boolean): Secondary extinguishing mode for non-character entities. Both values occur. Characters use their own extinguishing path.

## Returns

No return value.

## Notes

Client only. Observed option pairs are false/true and false/false.

See also: IsEntityOnFire, StartEntityFire, IsEntityBeingDamagedByFire
