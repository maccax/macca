---
name: ApplyPedBlackboardPresetByIndex
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# ApplyPedBlackboardPresetByIndex

Applies a four-byte preset to the ped's blackboard if its condition passes. A missing key uses the default key. An invalid index writes zero to that key.

```lua
ApplyPedBlackboardPresetByIndex(ped: Ped, entryIndex: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyPedBlackboardPresetByIndex(ped, entryIndex)
```
