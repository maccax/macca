---
name: GetDrawTargetEntryPercentage
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetDrawTargetEntryPercentage

Returns the entry position as a percentage of its range, or zero for an unsupported mode or a range that is too short.

```lua
GetDrawTargetEntryPercentage(targetIndex: integer): number
```

## Parameters

- `targetIndex` (integer): Draw target index, from 0 to 7.

## Returns

Returns the entry position as a percentage of its range, or zero for an unsupported mode or a range that is too short.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetDrawTargetEntryPercentage(targetIndex)
```
