---
name: TryGetLaunchLinkGuid
kind: native
category: CLOCK
status: stable
confidence: verified
---

# TryGetLaunchLinkGuid

Parses a launch link parameter as a sixteen-byte identifier. Returns true on successful conversion.

```lua
TryGetLaunchLinkGuid(launchKey: Hash): (boolean, bytes[16])
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

- `result` (boolean): Parses a launch link parameter as a sixteen-byte identifier. Returns true on successful conversion.
- `guidOut` (bytes[16]): Receives the sixteen bytes of the parsed identifier.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, guidOut = TryGetLaunchLinkGuid(launchKey)
print(result, guidOut)
```
