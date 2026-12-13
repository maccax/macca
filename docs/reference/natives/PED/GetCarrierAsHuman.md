---
name: GetCarrierAsHuman
kind: native
category: PED
status: experimental
confidence: strong
---

# GetCarrierAsHuman

Looks up the human character carrying the entity.

```lua
GetCarrierAsHuman(entity: Entity): Ped
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

Handle of the human carrying the entity, or 0 if no human carrier resolves.

## Notes

Client only.

See also: GetCarrierAsPed, GetFirstEntityPedIsCarrying
