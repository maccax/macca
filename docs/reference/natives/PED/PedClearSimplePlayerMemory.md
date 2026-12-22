---
name: PedClearSimplePlayerMemory
kind: native
category: PED
status: experimental
confidence: verified
---

# PedClearSimplePlayerMemory

Clears the ped's simple player memory for the selected type.

```lua
PedClearSimplePlayerMemory(ped: Ped, memoryId: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `memoryId` (integer): Player memory type from 0 through 70.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
PedClearSimplePlayerMemory(ped, memoryId)
```
