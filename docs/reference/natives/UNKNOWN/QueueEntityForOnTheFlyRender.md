---
name: QueueEntityForOnTheFlyRender
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# QueueEntityForOnTheFlyRender

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a character or vehicle under the active preset. Returns false for a missing, already queued or unsupported entity.

```lua
QueueEntityForOnTheFlyRender(renderKey: Hash, entity: Entity, option: integer): boolean
```

## Parameters

- `renderKey` (Hash): Render key associated with the request.
- `entity` (Entity): Live world entity.
- `option` (integer): Option passed as a byte, zero observed.

## Returns

Queues a character or vehicle under the active preset. Returns false for a missing, already queued or unsupported entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- renderKey: render key associated with the request
-- option: option passed as a byte, zero observed
print(QueueEntityForOnTheFlyRender(renderKey, PlayerPedId(), option))
```
