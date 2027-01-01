# Voice chat

Your players hear those around them, on the right side, and lower with the distance. Macca does it by itself: no other program, no account, no port to open, nothing to install.

## Turn it on

In `server.cfg`, then restart the server:

```
setr voice_enabled 1
```

`setr`, not `set`: the game of each player reads it too. The console answers with how far each voice carries.

Each player keeps the last word. In their launcher, the **Voice** page chooses their microphone, their headphones and a volume, tries them, or turns the voices off. On your server, their keys are in the settings of the
game, under **Server key bindings**.

| | Keyboard | Controller |
|---|---|---|
| Talk to those around | hold N | the button they choose |
| Talk on the radio too | hold left ALT | the button they choose |
| Whisper, talk or shout | F11 | the button they choose |

**Only their own key opens their microphone.** Neither you, nor a script, nor Macca can. A server passes the voices on and keeps nothing: there is no recording.

## How far a voice carries

```
setr voice_whisperMeters 3
setr voice_talkMeters 12
setr voice_shoutMeters 30
```

From 0 to 200 metres; these are the values without a line of yours. A player hears six voices at a time, the loudest ones: in a crowd, those who are close.

## Radios, phones, silence

They come from your resources: a job opens its radio, a phone puts two players in a call, a hospital silences the dead. Nobody is on a radio until a script puts them there. The functions and two examples:
[lua-api.md](../scripting/lua-api.md#voice-chat).

Macca draws nothing in the game. To show who is talking, take `macca-example-voice` from `resources/[examples]` and change it, or write yours.

## A machine of their own

The voices share the line of the game server. When that line is short, or if you want nothing in the way of the game, give them another machine. One can serve all your servers.

1. On that machine, [install the Macca server](installing.md), then start it with `--voice`. On Linux:

   ```
   sudo -u macca /opt/macca-server/start.sh --voice
   ```

   On Windows, in PowerShell, from your data folder:

   ```
   ..\artifacts\<version>\macca-server.exe --voice
   ```

   It runs no resource, no game and no web console. The first time, it writes `voice.cfg` and `secrets.cfg` in your data folder, says that `voice_key` is missing, and stops. Its port is in `voice.cfg`: 30122, to open in UDP.

2. In `secrets.cfg`, on that machine and on each game server, the same secret, 16 characters at least:

   ```
   set voice_key "a long sentence of your own"
   ```

3. On each game server, in `server.cfg`:

   ```
   setr voice_enabled 1
   set voice_server "voice.example.com:30122"
   ```

   Each player receives this address as you wrote it, so it must be one they can reach. An address of your own network, or the name of a container, joins your two machines, but a player from elsewhere does not get there. `127.0.0.1` means "this very machine": it is only good for trying everything, the game included, on one PC.

Start both. Each console says that the other is there. Nothing changes for your scripts, nor for your players: their game receives a ticket and connects by itself. If that machine falls, the game goes on without voices, and
they come back with it.

## What it costs

Measured on 26 December 2026 on a desktop PC (Core i7-12700F, Windows 11), with 200 players who only talk and listen:

| | Processor of the server | Sent to each player |
|---|---|---|
| Nobody talks | 2% of one core | nothing |
| One player in four talks, and each hears six voices | 20 to 25% of one core | 22 KB per second |
| Everyone talks at once, and each hears six voices, the most there can be | 31 to 39% of one core | 22 KB per second |

A player who hears one voice receives 4 KB per second. The numbers of your own server are in [metrics.md](metrics.md).

From mouth to ear, a voice takes about a tenth of a second on the same network. The line adds its own trip: 205 to 235 ms between two players who both have a ping of 140 ms, with one packet lost in a hundred.

## If something is wrong

| What you see | Why |
|---|---|
| Nobody has a microphone | `voice_enabled` was written with `set`: the console says so. It takes `setr` |
| One player cannot talk | no microphone is plugged in, or Windows refuses it to every program: the **Voice** page of their launcher says which, and opens the right settings |
| One player hears nobody | they turned the voices off in their launcher, or their antivirus took `macca-voice.exe` away: their launcher says it |
| Nobody answers on the radio | no script put them on that channel, or they only listen: `AddPlayerToVoiceChannel(player, channel, false)` |
| Both consoles say "connected", and players from elsewhere hear nobody | `voice_server` is an address of your own network: the console of the game server says so. Or the port of the voice machine is closed to them |
| "Voice machine ...: not connected" | its port is closed, in UDP, or `voice_key` is not the same on both sides |
