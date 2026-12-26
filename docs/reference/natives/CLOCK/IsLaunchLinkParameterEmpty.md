---
name: IsLaunchLinkParameterEmpty
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# IsLaunchLinkParameterEmpty

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a parameter is present with no value in the active link. A missing key returns false.

```lua
IsLaunchLinkParameterEmpty(launchKey: Hash): boolean
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

Checks whether a parameter is present with no value in the active link. A missing key returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsLaunchLinkParameterEmpty(launchKey)
```
