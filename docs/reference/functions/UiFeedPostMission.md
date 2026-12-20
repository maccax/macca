---
name: UiFeedPostMission
kind: function
category: HUD
status: stable
confidence: verified
---

# UiFeedPostMission

Shows the title of a mission, as when it begins.

```lua
UiFeedPostMission(title: string, seconds?: number, style?: Hash): integer
```

## Parameters

- `title` (string): The title.
- `seconds` (number): How long it stays, 5 by default; -1 keeps it until UiFeedRemoveMessage, or until the resource stops.
- `style` (Hash): The look, one of the game; leave it out.

## Returns

The number of the message, for UiFeedRemoveMessage; 0 when the game refuses it.

## Notes

Client only. At the bottom right, in pink. Its channel is 6. A number does not promise that it shows: the game queues its messages and can drop one. Seen in game on 20/12/2026.

## Example

```lua
UiFeedPostMission('The harbour job', 4)
```

See also: UiFeedPostCentral, UilogSetCachedObjective, UiFeedRemoveMessage
