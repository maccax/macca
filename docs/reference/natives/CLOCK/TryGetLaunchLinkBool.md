---
name: TryGetLaunchLinkBool
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# TryGetLaunchLinkBool

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetLaunchLinkBool(launchKey)
```
