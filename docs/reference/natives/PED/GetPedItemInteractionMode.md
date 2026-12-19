---
name: GetPedItemInteractionMode
kind: native
category: PED
status: experimental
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

Experimental client call.
