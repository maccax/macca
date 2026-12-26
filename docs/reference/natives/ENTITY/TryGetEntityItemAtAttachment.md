---
name: TryGetEntityItemAtAttachment
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# TryGetEntityItemAtAttachment

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up the item record for an attachment slot on the entity.

```lua
TryGetEntityItemAtAttachment(entity: Entity, slotHash: Hash): (boolean, bytes[40])
```

## Parameters

- `entity` (Entity): Existing world entity.
- `slotHash` (Hash): Slot key, such as HUMAN_LEFT_HAND or HUMAN_RIGHT_HAND.

## Returns

- `result` (boolean): Looks up the item record for an attachment slot on the entity.
- `record` (bytes[40]): 40-byte record receiving the object reference and identifiers.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- slotHash: slot key, such as HUMAN_LEFT_HAND or HUMAN_RIGHT_HAND
print(TryGetEntityItemAtAttachment(PlayerPedId(), slotHash))
```
