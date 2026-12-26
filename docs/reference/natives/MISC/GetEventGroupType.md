---
name: GetEventGroupType
kind: native
category: MISC
status: stable
confidence: strong
---

# GetEventGroupType

Reads the event group category code. A missing definition returns zero.

```lua
GetEventGroupType(groupId: integer): uint32
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

The event group's category code, or 0 if its definition is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupType(0))
```
