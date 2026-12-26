---
name: AttachVolumeLockToEntity
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# AttachVolumeLockToEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the volume lock to follow an entity. The command can be dropped if the queue is full.

```lua
AttachVolumeLockToEntity(lockId: integer, entity: Entity): void
```

## Parameters

- `lockId` (integer): Active lock ID from GetVolumeLockIdFromRequest, from 100 to 227.
- `entity` (Entity): Entity whose position the lock should follow.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AttachVolumeLockToEntity(lockId, entity)
```
