---
name: GetEventGroupEntryLabelHash
kind: native
category: CAMERA
status: stable
confidence: strong
---

# GetEventGroupEntryLabelHash

Reads the label key of an entry. A missing entry returns zero.

```lua
GetEventGroupEntryLabelHash(groupId: uint32, index: uint32): Hash
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `index` (uint32): Zero-based entry index.

## Returns

The entry's label key, or 0 if the entry is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupEntryLabelHash(0, 0))
```
