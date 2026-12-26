---
name: GetCurrentPedItemInteractionCode
kind: native
category: PED
status: stable
confidence: strong
---

# GetCurrentPedItemInteractionCode

Reads the active ped item interaction code, or -1 if unavailable.

```lua
GetCurrentPedItemInteractionCode(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to use.

## Returns

The ped's current item interaction code, or -1 if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentPedItemInteractionCode(PlayerPedId()))
```
