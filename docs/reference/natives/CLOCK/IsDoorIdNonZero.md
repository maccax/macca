---
name: IsDoorIdNonZero
kind: native
category: CLOCK
status: stable
confidence: verified
---

# IsDoorIdNonZero

Checks only whether the supplied ID is nonzero. A missing door may still return true.

```lua
IsDoorIdNonZero(doorId: int64): boolean
```

## Parameters

- `doorId` (int64): 64-bit door ID obtained by resolving its hash.

## Returns

Checks only whether the supplied ID is nonzero. A missing door may still return true.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsDoorIdNonZero(0))
```
