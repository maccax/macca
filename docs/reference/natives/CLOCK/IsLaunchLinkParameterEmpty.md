---
name: IsLaunchLinkParameterEmpty
kind: native
category: CLOCK
status: stable
confidence: strong
---

# IsLaunchLinkParameterEmpty

Checks whether a parameter is present with no value in the active link. A missing key returns false.

```lua
IsLaunchLinkParameterEmpty(launchKey: Hash): boolean
```

## Parameters

- `launchKey` (Hash): Hash of the launch link parameter name.

## Returns

True if the active link contains the parameter key without a value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLaunchLinkParameterEmpty(launchKey))
```
