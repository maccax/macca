---
name: GetWorldEventGroupCodeAtIndex
kind: native
category: CAM
status: stable
confidence: verified
---

# GetWorldEventGroupCodeAtIndex

Returns a group code or zero for a missing group or invalid index.

```lua
GetWorldEventGroupCodeAtIndex(groupId: integer, index: integer): integer
```

## Parameters

- `groupId` (integer): World event group ID.
- `index` (integer): Zero-based index below the number of codes.

## Returns

The group code at that index, or 0 for a missing group or invalid index.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWorldEventGroupCodeAtIndex(0, 0))
```
