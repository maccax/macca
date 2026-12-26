---
name: ClearPerscharVehicleByHash
kind: native
category: PED
status: stable
confidence: verified
---

# ClearPerscharVehicleByHash

Clears the persistent character's current vehicle link.

```lua
ClearPerscharVehicleByHash(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPerscharVehicleByHash(characterHash)
```
