---
name: GetEventGroupBlip
kind: native
category: SCRIPT
status: stable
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

The entry's map marker via the linked group if present, or 0 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupBlip(0, 0))
```
