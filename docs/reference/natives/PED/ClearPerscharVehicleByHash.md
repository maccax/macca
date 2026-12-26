---
name: ClearPerscharVehicleByHash
kind: native
category: PED
status: experimental
confidence: verified
---

# ClearPerscharVehicleByHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the persistent character's current vehicle link.

```lua
ClearPerscharVehicleByHash(characterHash: Hash): void
```

## Parameters

- `characterHash` (Hash): Registered persistent character hash.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPerscharVehicleByHash(characterHash)
```
