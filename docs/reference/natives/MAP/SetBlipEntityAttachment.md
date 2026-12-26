---
name: SetBlipEntityAttachment
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetBlipEntityAttachment

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes a blip's entity attachment and returns a blip identifier. Check the attachment on the blip itself.

```lua
SetBlipEntityAttachment(blip: integer, target: bytes[16], groupHash: Hash, markerOption: integer, markerSwitch: boolean): integer
```

## Parameters

- `blip` (integer): Live blip owned by the context.
- `target` (bytes[16]): Managed reference to the target entity.
- `groupHash` (Hash): Blip group recognized by the manager.
- `markerOption` (integer): Attachment option, zero observed.
- `markerSwitch` (boolean): Attachment switch, true observed.

## Returns

Changes a blip's entity attachment and returns a blip identifier. Check the attachment on the blip itself.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- blip: live blip owned by the context
-- target: managed reference to the target entity
-- groupHash: blip group recognized by the manager
-- markerOption: attachment option, zero observed
print(SetBlipEntityAttachment(blip, target, groupHash, markerOption, true))
```
