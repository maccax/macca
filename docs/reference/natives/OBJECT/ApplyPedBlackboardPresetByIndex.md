---
name: ApplyPedBlackboardPresetByIndex
kind: native
category: OBJECT
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyPedBlackboardPresetByIndex(PlayerPedId(), 0)
```
