---
name: AttachVolumeToEntityById
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# AttachVolumeToEntityById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Attaches a volume identified by ID to an entity with an offset. Returns false if either reference cannot be resolved.

```lua
AttachVolumeToEntityById(volumeId: uint32, entity: Entity, offset: vector3, optionA: boolean, optionB: boolean, mode: integer): boolean
```

## Parameters

- `volumeId` (uint32): Identifier of an existing volume.
- `entity` (Entity): Existing world entity.
- `offset` (vector3): Volume offset relative to the entity.
- `optionA` (boolean): First option, effect not confirmed yet.
- `optionB` (boolean): Second option, effect not confirmed yet.
- `mode` (integer): Attachment mode, -1 observed.

## Returns

Attaches a volume identified by ID to an entity with an offset. Returns false if either reference cannot be resolved.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- mode: attachment mode, -1 observed
print(AttachVolumeToEntityById(volumeId, PlayerPedId(), GetEntityCoords(PlayerPedId()), true, true, mode))
```
