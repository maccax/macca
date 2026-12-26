---
name: SetEntityThreatTier
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityThreatTier

Assigns a threat tier to this entity.

```lua
SetEntityThreatTier(entity: Entity, tier: integer = 2, threatOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `tier` (integer): Threat tier, 0 through 3. The meaning of each tier is not confirmed yet. Seen in the game: 2.
- `threatOption` (boolean): Additional switch applied with the selected tier. Its effect is not confirmed yet. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityThreatTier(PlayerPedId())
```
