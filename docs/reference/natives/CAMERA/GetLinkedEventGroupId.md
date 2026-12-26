---
name: GetLinkedEventGroupId
kind: native
category: CAMERA
status: stable
confidence: strong
---

# GetLinkedEventGroupId

Returns the linked group identifier or zero if there is no link.

```lua
GetLinkedEventGroupId(groupId: integer): uint32
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

The linked group's ID, or 0 if there is no link.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetLinkedEventGroupId(0))
```
