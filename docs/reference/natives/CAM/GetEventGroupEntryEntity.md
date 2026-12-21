---
name: GetEventGroupEntryEntity
kind: native
category: CAM
status: stable
confidence: strong
---

# GetEventGroupEntryEntity

Finds the entity linked to a world event group entry.

```lua
GetEventGroupEntryEntity(entryKey: int64): Entity
```

## Parameters

- `entryKey` (int64): Packed key with group in the low half and index in the high half.

## Returns

Finds the entity linked to a world event group entry.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryEntity(0))
```
