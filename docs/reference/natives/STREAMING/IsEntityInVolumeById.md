---
name: IsEntityInVolumeById
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsEntityInVolumeById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an entity belongs to the specified volume with an optional test.

```lua
IsEntityInVolumeById(entity: Entity, volumeId: integer, option: boolean): boolean
```

## Parameters

- `entity` (Entity): Handle of an existing entity.
- `volumeId` (integer): Existing volume ID.
- `option` (boolean): Option with an unknown effect.

## Returns

Checks whether an entity belongs to the specified volume with an optional test.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsEntityInVolumeById(entity, volumeId, option)
```
