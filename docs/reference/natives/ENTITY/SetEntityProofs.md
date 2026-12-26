---
name: SetEntityProofs
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityProofs

Replaces the entity's damage protection flags.

```lua
SetEntityProofs(entity: Entity, proofMask: integer, extraProof: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `proofMask` (integer): 32-bit combination of damage protections. Use a known mask or read the current mask before editing. 2 is fire; the others are not confirmed. Seen in the game: 0, 98, 2, 55.
- `extraProof` (boolean): Controls one additional protection independently of the packed mask. Seen in the game: 0, 1.

## Returns

No return value.

## Notes

Client only. 2 protects from fire: a burning ped keeps its health, and one protected before does not catch fire (measured in game on 24/12/2026). It does not save a ped from what puts it out: StopEntityFire kills it. The other protections were read in the game, not tried on their own.

## Example

```lua
-- fire does not hurt this ped
SetEntityProofs(PlayerPedId(), 2, false)
```

See also: GetEntityProofs, StartEntityFire, StopEntityFire
