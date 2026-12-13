---
name: RequestCarriableConfig
kind: native
category: TASK
status: experimental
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

Client only. Requires the owning script VM and access to VM calls. Keep the same configuration and entity when checking readiness in the owning script.
