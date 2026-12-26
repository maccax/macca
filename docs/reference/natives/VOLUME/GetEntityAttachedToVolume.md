---
name: GetEntityAttachedToVolume
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetEntityAttachedToVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the entity linked to the volume or an empty reference when no link is found.

```lua
GetEntityAttachedToVolume(volumeId: integer): Entity
```

## Parameters

- `volumeId` (integer): Existing volume ID.

## Returns

Returns the entity linked to the volume or an empty reference when no link is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityAttachedToVolume(volumeId)
```
