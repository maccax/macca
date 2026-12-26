---
name: GetDoorLinkedEntity
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetDoorLinkedEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks for an entity linked to the door and returns an empty reference if none is found.

```lua
GetDoorLinkedEntity(doorId: int64): Entity
```

## Parameters

- `doorId` (int64): 64-bit door ID obtained by resolving its hash.

## Returns

Looks for an entity linked to the door and returns an empty reference if none is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetDoorLinkedEntity(GetDoorIdFromHash(0x0001776E)))
```
