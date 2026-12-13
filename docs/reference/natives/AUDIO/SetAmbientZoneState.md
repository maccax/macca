---
name: SetAmbientZoneState
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# SetAmbientZoneState

Sets the activation state of an ambient audio zone.

```lua
SetAmbientZoneState(zoneHash: Hash, enabled: boolean, forceUpdate: boolean): void
```

## Parameters

- `zoneHash` (Hash): Name key of the zone to configure or display.
- `enabled` (boolean): True enables the named behavior. False disables it.
- `forceUpdate` (boolean): Candidate switch for forcing an immediate audio-zone update.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
