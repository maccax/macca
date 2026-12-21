---
name: PlayAmbientSpeechOnEntity
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# PlayAmbientSpeechOnEntity

Requests ambient speech attached to the entity and reports whether it was accepted.

```lua
PlayAmbientSpeechOnEntity(entity: Entity, speechInfo: int64): boolean
```

## Parameters

- `entity` (Entity): Valid world entity.
- `speechInfo` (int64): Managed speech object with a valid header, data and internal references.

## Returns

Requests ambient speech attached to the entity and reports whether it was accepted.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
PlayAmbientSpeechOnEntity(entity, speechInfo)
```
