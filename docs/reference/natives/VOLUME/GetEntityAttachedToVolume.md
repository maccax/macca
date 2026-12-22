---
name: GetEntityAttachedToVolume
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetEntityAttachedToVolume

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
