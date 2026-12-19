---
name: SetMinimapZone
kind: native
category: MAP
status: stable
confidence: strong
---

# SetMinimapZone

Selects the zone displayed on the minimap.

```lua
SetMinimapZone(zoneHash: Hash): void
```

## Parameters

- `zoneHash` (Hash): Name key of the zone to configure or display.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetMinimapZone(zoneHash)
```
