---
name: HasRequestedCarriableConfigLoaded
kind: native
category: TASK
status: stable
confidence: strong
---

# HasRequestedCarriableConfigLoaded

Checks whether the requested carriable configuration is loaded.

```lua
HasRequestedCarriableConfigLoaded(configHash: Hash, entity: Entity): boolean
```

## Parameters

- `configHash` (Hash): 32-bit configuration identifier.
- `entity` (Entity): World entity affected by the operation.

## Returns

true if the requested carriable configuration is loaded, otherwise false.

## Notes

Client only. Requires the owning script VM and access to VM calls. Query the configuration from the script that owns the request. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasRequestedCarriableConfigLoaded(configHash, PlayerPedId()))
```
