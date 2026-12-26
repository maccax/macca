---
name: TryGetLaunchLinkHash
kind: native
category: CLOCK
status: stable
confidence: verified
---

# TryGetLaunchLinkHash

Computes the hash of a text parameter from the active launch link.

```lua
TryGetLaunchLinkHash(launchKey: Hash): (boolean, Hash)
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

- `result` (boolean): Computes the hash of a text parameter from the active launch link.
- `launchHashOut` (Hash): Receives the hash of the parameter text.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, launchHashOut = TryGetLaunchLinkHash(launchKey)
print(result, launchHashOut)
```
