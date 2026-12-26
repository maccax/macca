---
name: TryGetLaunchLinkGuid
kind: native
category: CLOCK
status: experimental
confidence: verified
---

# TryGetLaunchLinkGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetLaunchLinkGuid(launchKey)
```
