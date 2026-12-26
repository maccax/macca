---
name: TryGetLaunchLinkInt
kind: native
category: CLOCK
status: stable
confidence: verified
---

# TryGetLaunchLinkInt

Reads a launch link integer in decimal or in hexadecimal with the 0x prefix.

```lua
TryGetLaunchLinkInt(launchKey: Hash): (boolean, integer)
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

- `result` (boolean): Reads a launch link integer in decimal or in hexadecimal with the 0x prefix.
- `signedOut` (integer): Receives the 32-bit integer on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, signedOut = TryGetLaunchLinkInt(launchKey)
print(result, signedOut)
```
