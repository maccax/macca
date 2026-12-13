---
name: HasRequestedCarriableConfigLoaded
kind: native
category: TASK
status: experimental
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

Client only. Requires the owning script VM and access to VM calls. Query the configuration from the script that owns the request.
