---
name: Unnamed_14058
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14058

Looks up a spatial entry on the entity by key. On success it writes two 16-byte outputs containing position and a rotation derived from the bone transform.

```lua
Unnamed_14058(entity: Entity, boneKey: integer, positionOut: output pointer, rotationOut: output pointer, mode: boolean): boolean
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `boneKey` (integer): 32-bit key for the spatial entry to look up.
- `positionOut` (output pointer): Writable storage for the calculated position. The observed memory access extends at least 16 bytes from the base.
- `rotationOut` (output pointer): Writable storage for the derived rotation.
- `mode` (boolean): Processing mode. The full mapping is unconfirmed. Observed values (1).

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetEntitySpeed

Nobody knows its real name yet: `Unnamed_14058` is a placeholder. An idea? Open an issue.
