---
name: TryGetLaunchLinkHash
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# TryGetLaunchLinkHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
