# Installing a server

From nothing to a server you join from your own PC, then your first resource.

During the development phase, only private, free, invitation-only test servers are allowed: [guidelines](../../GUIDELINES.md).

## On Windows

1. Take `macca-server-installer-<version>.exe` in [macca-releases](https://github.com/maccax/macca-releases/releases). To check that the file is ours, open PowerShell in its folder and paste this line, with the
   value that `SHA256SUMS.txt` gives for it, both without the `< >`. It must answer `True`:

   ```
   (Get-FileHash .\macca-server-installer-<version>.exe).Hash -eq '<the value>'
   ```

   Then run it. Windows may say that it does not know the publisher: the program has no Windows certificate yet.
2. **Where should the server go?** Two folders: the program, which changes with each version, and your data (settings, resources, key), which stays. The ones it offers are fine.
3. **Your server**: a name, a port (30121 unless your host gave you another one), and who can join. Start with *This PC*.
4. **Resources**: nothing is installed unless you choose it. *Macca resources* share the time, the weather and the police; *Examples* are there to read and copy. The *admin menu* (F6) only opens
   for the players you give the right to: see [below](#give-yourself-the-rights).
5. **Start the server.** It opens in its own window. `help` lists the commands, `quit` stops it. Two shortcuts wait on your Desktop: one starts the server, the other opens its [web console](console.md).

### Without a window

For a script, a host, or several servers on one machine. The same file, from PowerShell:

```
$p = Start-Process .\macca-server-installer-<version>.exe '--install --folder "D:\My server" --name "My server" --port 30121' -Wait -PassThru -NoNewWindow
$p.ExitCode
```

- `--folder` holds everything: the program in `artifacts\<version>`, your data in `server-data`. The same command with a newer installer updates the server and changes nothing in your data.
- Only this PC can join, until you add `--public`: go through [opening.md](opening.md) first. `--firewall` opens the port in Windows: run PowerShell as administrator.
- `--resources macca,admin-menu,examples` places what you name. Without it, nothing.
- A second server on the same machine needs its own folder, its own `--port`, and its own `console_port` in its `config_sv.cfg` (40121, for example): [console.md](console.md).
- `--start` starts the server afterwards. `--help` lists the rest.
- It answers `0` when the server is installed, `1` when it is not, `2` when an option is wrong, `3` when it is installed but the port, the shortcut or the start did not follow.

## On Linux

x86-64, glibc 2.31 or newer: Debian 11, Ubuntu 20.04 and later. Put the version you want in the first line.

```
V=0.8.1
B=https://github.com/maccax/macca-releases/releases/download/macca-server-$V
curl -fLO $B/macca-server-$V-linux-x64.tar.gz
curl -fLO $B/SHA256SUMS.txt
sha256sum --ignore-missing -c SHA256SUMS.txt

sudo mkdir -p /opt/macca-server/data
sudo tar -xzf macca-server-$V-linux-x64.tar.gz --strip-components=1 -C /opt/macca-server
sudo useradd --system macca
sudo chown macca /opt/macca-server/data
sudo -u macca /opt/macca-server/start.sh
```

The server runs as `macca`, which owns `data` and nothing else: a flaw in a resource cannot change the program. The first start fills `data/` with your settings, your resources and your server's key.
`README.txt` says how to run it as a service, and [console.md](console.md) how to see it and restart it from a web page.

## Before anything else

Your data folder holds a file named `RECOVERY-KEY.txt`: move it off the machine, [keys.md](keys.md) says why. These pages call that folder `data`; with the Windows installer it is the second one you
chose, `server-data` unless you changed it.

## Join it

Leave the window of the server open and start the launcher, `Macca.exe`, the program your players use too: *Join localhost* appears on its home page. From another PC, go through [opening.md](opening.md), then [joining.md](joining.md).

## Your first resource

A resource is a folder in `resources`, in your data. Make `resources/hello` with three files:

```lua
-- manifest.lua
server_script 'server.lua'
client_script 'client.lua'
```

```lua
-- server.lua
print('Hello from my server')
```

```lua
-- client.lua
RegisterCommand('hello', function() print('Hello!') end)
```

Add `ensure hello` at the end of `server.cfg`, and start the server again: its console says "Hello from my server". In game, open the F8 console and type `hello`.

**Something is wrong?** What a client script or a page says, errors included, is in the F8 console of the game. What a server script says is in the window of the server, in its
[web console](console.md), and in the file of the day, in `data/logs`. The files are kept fourteen days, two gigabytes in all; a day that writes more than 256 MB starts a new file and keeps the one before (`....1.log`).
Text selected in the window holds the window, never the server.

## Give yourself the rights

At first nobody has any, not even you: no server command, no admin menu. Open `permissions.cfg`, in your data, and remove the `#` in front of these two lines:

```
add_principal identifier.ip:127.0.0.1 group.admin
add_ace group.admin command allow
```

Type `exec permissions.cfg` in the server's console: it reads the file again, without a restart. Whoever plays on the same PC as the server now has every command in the F8 console (try `restart hello`), and the admin menu with F6 if you installed it.

**Before you open the server to anyone else**, put the `#` back in front of the first line, `add_principal identifier.ip:127.0.0.1 group.admin`: behind a tunnel, every player seems to play on that PC, and would have
every command. The second line can stay, it says what your team may do. To be in that team from any PC, and to add somebody, use the Macca identifier: [opening.md](opening.md).

## What next

[What a resource can do](../scripting/lua-api.md), [the same in JavaScript or TypeScript](../scripting/javascript.md), and the examples, in the `[examples]` folder of the server's resources.

## Update

The home page of the [web console](console.md) says which version your server runs, and whether it is the latest. When a newer one is out, the console of the server says so too. It looks every six hours; nothing updates by itself.

**You do not have to update at the same time as your players.** Each side says what it can do when they connect, and every version since 0.7.0 joins every other.

- **Windows**: `quit`, then run the new installer and keep the same data folder. It only changes the program, and your Desktop shortcut starts the new version from then on. If other PCs join your server, Windows
  asks for your approval once more at the end: it ties its firewall rule to the program, and the program changes folder with each version. Without a window, run PowerShell as administrator and the rule follows by itself; otherwise the
  installer tells you, and answers `3`.
- **Linux**: `quit`, then the same commands with the new version, without `useradd`. `data/` is never in the archive.
