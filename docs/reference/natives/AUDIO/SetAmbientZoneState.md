---
name: SetAmbientZoneState
kind: native
category: AUDIO
status: stable
confidence: verified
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAmbientZoneState(zoneHash, true, true)
```
