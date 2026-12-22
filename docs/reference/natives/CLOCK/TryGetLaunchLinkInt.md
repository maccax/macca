---
name: TryGetLaunchLinkInt
kind: native
category: CLOCK
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetLaunchLinkInt(launchKey)
```
