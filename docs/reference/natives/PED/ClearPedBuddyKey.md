---
name: ClearPedBuddyKey
kind: native
category: PED
status: stable
confidence: verified
---

# ClearPedBuddyKey

Clears the ped's stored buddy entry.

```lua
ClearPedBuddyKey(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPedBuddyKey(PlayerPedId())
```
