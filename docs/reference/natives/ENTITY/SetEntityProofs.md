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
- `proofMask` (integer): 32-bit combination of damage protections. Use a known mask or read the current mask before editing. Individual damage classes are unconfirmed. Observed values (0, 98, 2, 55).
- `extraProof` (boolean): Controls one additional protection independently of the packed mask. Observed values (0, 1).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityProofs(PlayerPedId(), 0, true)
```

See also: GetEntityProofs
