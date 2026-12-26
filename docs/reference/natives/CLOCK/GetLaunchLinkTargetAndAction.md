---
name: GetLaunchLinkTargetAndAction
kind: native
category: CLOCK
status: experimental
confidence: strong
---

# GetLaunchLinkTargetAndAction

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the target and action codes of the launch link. Without a link, writes -1 to the first output only and returns false.

```lua
GetLaunchLinkTargetAndAction(): (boolean, integer, Hash)
```

## Returns

- `result` (boolean): Reads the target and action codes of the launch link. Without a link, writes -1 to the first output only and returns false.
- `launchTargetOut` (integer): Receives the first destination code, or -1 when the link is missing.
- `launchActionOut` (Hash): Receives the action hash only on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetLaunchLinkTargetAndAction()
```
