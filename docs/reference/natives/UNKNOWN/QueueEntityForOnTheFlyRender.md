---
name: QueueEntityForOnTheFlyRender
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# QueueEntityForOnTheFlyRender

Queues a character or vehicle under the active preset. Returns false for a missing, already queued or unsupported entity.

```lua
QueueEntityForOnTheFlyRender(renderKey: Hash, entity: Entity, option: integer): boolean
```

## Parameters

- `renderKey` (Hash): Render key associated with the request.
- `entity` (Entity): Live world entity.
- `option` (integer): Option passed as a byte, zero observed.

## Returns

True if the entity was queued, false for missing, unsupported or already queued entities.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(QueueEntityForOnTheFlyRender(renderKey, PlayerPedId(), 0))
```
