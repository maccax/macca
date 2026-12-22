---
name: TryGetLaunchLinkHash
kind: native
category: CLOCK
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetLaunchLinkHash(launchKey)
```
