---
name: RequestCarriableConfig
kind: native
category: TASK
status: stable
confidence: strong
---

# RequestCarriableConfig

Requests the carriable configuration for an entity.

```lua
RequestCarriableConfig(configHash: Hash, entity: Entity): void
```

## Parameters

- `configHash` (Hash): 32-bit configuration identifier.
- `entity` (Entity): World entity affected by the operation.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Keep the same configuration and entity when checking readiness in the owning script. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestCarriableConfig(configHash, PlayerPedId())
```
