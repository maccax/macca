---
name: GetEntityCollisionContact
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityCollisionContact

Returns an entity that touches this one.

```lua
GetEntityCollisionContact(entity: Entity): (boolean, Entity, int64)
```

## Parameters

- `entity` (Entity): Dynamic entity whose contacts are scanned.

## Returns

- `found` (boolean): True when the game found it.
- `contact` (Entity): The entity it touches.
- `detail` (int64): A value whose meaning is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, contact, detail = GetEntityCollisionContact(PlayerPedId())
print(found, contact, detail)
```
