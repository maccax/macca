---
name: SetPerscharVehicleModel
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# SetPerscharVehicleModel

Changes the vehicle model selected for a persistent character. The choice can propagate to linked records.

```lua
SetPerscharVehicleModel(characterHash: Hash, perscharVehicleModel: Model): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.
- `perscharVehicleModel` (Model): Registered 64-bit vehicle model identifier.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPerscharVehicleModel(characterHash, 'akane')
```
