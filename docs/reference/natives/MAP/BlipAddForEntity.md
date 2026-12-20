---
name: BlipAddForEntity
kind: native
category: MAP
status: stable
confidence: strong
---

# BlipAddForEntity

Creates a map marker attached to an entity. Returns zero if the entity cannot be resolved.

```lua
BlipAddForEntity(styleHash: Hash, entity: Entity, groupHash: Hash = 0xEA2BE367, markerOption: integer = 0, attachmentData: bytes[16]?, markerSwitch: boolean = true): integer
```

## Parameters

- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0xDB06A0D3, 0x811F9939, 0x977EADA5.
- `entity` (Entity): Live world entity whose state is queried or changed.
- `groupHash` (Hash): Group key used to label or look up an entity's attached marker. Observed examples include 0xEA2BE367.
- `markerOption` (integer): Additional integer passed when configuring an attached marker. Its meaning is unresolved. Observed examples include 0.
- `attachmentData` (bytes[16]): 16-byte block stored with the marker. The individual fields are unknown.
- `markerSwitch` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include true.

## Returns

A handle for the new map marker.

## Notes

Client only. The style, the entity, and nothing else are enough. The marker follows the entity. Seen in game on 20/12/2026.

## Example

```lua
local blip = BlipAddForEntity('blip_style_activity', GetVehiclePedIsUsing(PlayerPedId(), false))
SetBlipName(blip, 'My car')
```

See also: BlipAddForCoords, SetBlipName, RemoveBlip
