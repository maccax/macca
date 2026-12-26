---
name: TryGetLaunchLinkBool
kind: native
category: CLOCK
status: stable
confidence: verified
---

# TryGetLaunchLinkBool

Reads a boolean from the active launch link. Accepts true, yes, 1, false, no and 0. Returns false if parsing fails.

```lua
TryGetLaunchLinkBool(launchKey: Hash): (boolean, boolean)
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

- `result` (boolean): Reads a boolean from the active launch link. Accepts true, yes, 1, false, no and 0. Returns false if parsing fails.
- `boolOut` (boolean): Receives the decoded boolean in one byte.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, boolOut = TryGetLaunchLinkBool(launchKey)
print(result, boolOut)
```
