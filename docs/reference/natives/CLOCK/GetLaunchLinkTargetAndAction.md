---
name: GetLaunchLinkTargetAndAction
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetLaunchLinkTargetAndAction

Reads the target and action codes of the launch link. Without a link, writes -1 to the first output only and returns false.

```lua
GetLaunchLinkTargetAndAction(): (boolean, integer, Hash)
```

## Returns

- `result` (boolean): Reads the target and action codes of the launch link. Without a link, writes -1 to the first output only and returns false.
- `launchTargetOut` (integer): Receives the first destination code, or -1 when the link is missing.
- `launchActionOut` (Hash): Receives the action hash only on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, launchTargetOut, launchActionOut = GetLaunchLinkTargetAndAction()
print(result, launchTargetOut, launchActionOut)
```
