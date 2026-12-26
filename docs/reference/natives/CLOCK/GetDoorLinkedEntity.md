---
name: GetDoorLinkedEntity
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetDoorLinkedEntity

Looks for an entity linked to the door and returns an empty reference if none is found.

```lua
GetDoorLinkedEntity(doorId: int64): Entity
```

## Parameters

- `doorId` (int64): 64-bit door ID obtained by resolving its hash.

## Returns

The entity linked to the door, or an empty reference if none is linked.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDoorLinkedEntity(0))
```
