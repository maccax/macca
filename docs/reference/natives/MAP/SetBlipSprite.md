---
name: SetBlipSprite
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetBlipSprite

Selects the icon drawn for a map marker.

```lua
SetBlipSprite(blip: integer, spriteHash: Hash, spriteOption: boolean): void
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `spriteHash` (Hash): Name key of the marker icon to display. Common examples include 0x057A44AF, 0xE999C33F, 0x2ACF9578, 0x45F4316D, 0x0605EE31, 0x0985827F, 0x7FF8CC47, 0x8514E071, 0x338A29B8, 0x1BB6695D, 0x0D26C6C3, 0x55CACA67.
- `spriteOption` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include true, false.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: DoesBlipExist, RemoveBlip, BlipAddModifier, BlipAddForStyle
