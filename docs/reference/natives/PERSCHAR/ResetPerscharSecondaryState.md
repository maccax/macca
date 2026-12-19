---
name: ResetPerscharSecondaryState
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# ResetPerscharSecondaryState

Resets a persistent character's secondary state from 7 to 0 and requests a refresh.

```lua
ResetPerscharSecondaryState(perschar: Entity): void
```

## Parameters

- `perschar` (Entity): Persistent character handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPerscharSecondaryState(PlayerPedId())
```

See also: ForceDespawnPerschar, RevivePerschar
