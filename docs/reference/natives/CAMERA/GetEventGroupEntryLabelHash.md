---
name: GetEventGroupEntryLabelHash
kind: native
category: CAMERA
status: experimental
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

Reads the label key of an entry. A missing entry returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- index: zero-based entry index
print(GetEventGroupEntryLabelHash(groupId, index))
```
