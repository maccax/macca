---
name: GetEntityCollisionContact
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityCollisionContact

Looks up a contact entity and its associated data. Clears both outputs on failure.

```lua
GetEntityCollisionContact(entity: Entity): (boolean, Entity, int64)
```

## Parameters

- `entity` (Entity): Dynamic entity whose contacts are scanned.

## Returns

- `result` (boolean): result
- `contact` (Entity): contact
- `detail` (int64): detail

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, contact, detail = GetEntityCollisionContact(PlayerPedId())
print(result, contact, detail)
```
