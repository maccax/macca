---
name: SetEntityThreatTier
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# SetEntityThreatTier

Assigns a threat tier to this entity.

```lua
SetEntityThreatTier(entity: Entity, tier: integer, threatOption: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `tier` (integer): Threat tier, 0 through 3. The meaning of each tier remains unconfirmed. Observed values (2).
- `threatOption` (boolean): Additional switch applied with the selected tier. Its effect is unconfirmed. Observed values (0).

## Returns

No return value.

## Notes

Experimental client call.
