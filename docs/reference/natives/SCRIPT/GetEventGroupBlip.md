---
name: GetEventGroupBlip
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetEventGroupBlip

Finds the entry's map blip, following a linked group if present. Returns zero if no blip is available.

```lua
GetEventGroupBlip(groupId: uint32, index: integer): integer
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `index` (integer): Zero-based index or -1 for the first available blip.

## Returns

Finds the entry's map blip, following a linked group if present. Returns zero if no blip is available.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- index: zero-based index or -1 for the first available blip
print(GetEventGroupBlip(groupId, index))
```
