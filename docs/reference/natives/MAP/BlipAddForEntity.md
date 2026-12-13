---
name: BlipAddForEntity
kind: native
category: MAP
status: experimental
confidence: probable
---

# BlipAddForEntity

Creates a map marker attached to an entity. Returns zero if the entity cannot be resolved.

```lua
BlipAddForEntity(styleHash: Hash, entity: Entity, groupHash: Hash, markerOption: integer, attachmentData: string, markerSwitch: boolean): integer
```

## Parameters

- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0xDB06A0D3, 0x811F9939, 0x977EADA5.
- `entity` (Entity): Live world entity whose state is queried or changed.
- `groupHash` (Hash): Group key used to label or look up an entity’s attached marker. Observed examples include 0xEA2BE367.
- `markerOption` (integer): Additional integer passed when configuring an attached marker. Its meaning is unresolved. Observed examples include 0.
- `attachmentData` (string): Sixteen bytes copied as one argument. Field meanings and the accepted layout remain unconfirmed.
- `markerSwitch` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include true.

## Returns

A handle for the new map marker.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
