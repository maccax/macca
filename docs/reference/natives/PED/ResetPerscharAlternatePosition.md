---
name: ResetPerscharAlternatePosition
kind: native
category: PED
status: stable
confidence: strong
---

# ResetPerscharAlternatePosition

Clears the persistent character's alternate position if active.

```lua
ResetPerscharAlternatePosition(perschar: Entity): void
```

## Parameters

- `perschar` (Entity): Live persistent character handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetPerscharAlternatePosition(PlayerPedId())
```
