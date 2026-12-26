---
name: GetEventGroupPropertyByKey
kind: native
category: MISC
status: stable
confidence: strong
---

# GetEventGroupPropertyByKey

Reads a numeric event group property, or zero if the key is missing.

```lua
GetEventGroupPropertyByKey(groupId: integer, propertyKey: Hash): uint32
```

## Parameters

- `groupId` (integer): Group identifier.
- `propertyKey` (Hash): Nonzero property key.

## Returns

The event group's numeric property value, or 0 if the key is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupPropertyByKey(0, propertyKey))
```
