---
name: GetEntityAttachedToVolume
kind: native
category: VOLUME
status: stable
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

The entity attached to the volume, or an empty reference if no link exists.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityAttachedToVolume(0))
```
