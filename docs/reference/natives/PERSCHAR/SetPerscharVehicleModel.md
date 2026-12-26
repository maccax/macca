---
name: SetPerscharVehicleModel
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# SetPerscharVehicleModel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetPerscharVehicleModel(characterHash, perscharVehicleModel)
```
