---
name: GetPedItemInteractionMode
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedItemInteractionMode

Returns a code associated with the ped's item interaction, or minus one when unavailable.

```lua
GetPedItemInteractionMode(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Handle of the target ped.

## Returns

Signed 32-bit integer. Reads a signed field on a ped component.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedItemInteractionMode(PlayerPedId()))
```
