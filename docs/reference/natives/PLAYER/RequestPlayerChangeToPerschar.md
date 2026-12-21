---
name: RequestPlayerChangeToPerschar
kind: native
category: PLAYER
status: requires-vm-setting
confidence: probable
---

# RequestPlayerChangeToPerschar

Requests a story character switch by persistent identity.

```lua
RequestPlayerChangeToPerschar(characterHash: Hash, option1: boolean, option2: boolean, option3: boolean, contextData: bytes[8], taskToken: uint32): int64
```

## Parameters

- `characterHash` (Hash): Persistent story identity name or hash, such as 0x257E5BAC or 0x2FE5AF54, the two main characters.
- `option1` (boolean): Additional option. Its gameplay effect remains unknown.
- `option2` (boolean): Additional option. Its gameplay effect remains unknown.
- `option3` (boolean): Additional option. Its gameplay effect remains unknown.
- `contextData` (bytes[8]): Eight-byte context for the switch request. Its format remains unconfirmed.
- `taskToken` (uint32): Task token issued for the owning game script and request type.

## Returns

The task ID for switching to a persistent story character.

## Notes

Client only. Requires the game script VM setting and an active script VM. The task owner, context data and individual switch flags must be known before use. There is no public convenience wrapper for this story transition.

## Example

```lua
local function requestSwitch(characterHash, option1, option2, option3, contextData, taskToken)
    return RequestPlayerChangeToPerschar(characterHash, option1, option2, option3, contextData, taskToken)
end
```

See also: GetPartnerCharacterPed, IsPlayerSwitchInProgress
