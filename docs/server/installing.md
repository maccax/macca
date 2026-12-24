# Installing a server

From nothing to a server you join from your own PC, then your first resource.

During the development phase, only private, free, invitation-only test servers are allowed: [guidelines](../../GUIDELINES.md).

## On Windows

1. Take `macca-server-installer-<version>.exe` in [macca-releases](https://github.com/maccax/macca-releases/releases). To check that the file is ours, open PowerShell in its folder and paste this line, with the
   value that `SHA256SUMS.txt` gives for it. It must answer `True`:

   ```
   (Get-FileHash .\macca-server-installer-<version>.exe).Hash -eq '<the value>'
   ```

   Then run it. Windows may say that it does not know the publisher: the program has no Windows certificate yet.
2. **Where should the server go?** Two folders: the program, which changes with each version, and your data (settings, resources, key), which stays. The ones it offers are fine.
3. **Your server**: a name, a port (30121 unless your host gave you another one), and who can join. Start with *This PC*.
4. **Resources**: nothing is installed unless you choose it. *Macca resources* share the time, the weather and the police; *Examples* are there to read and copy. The *admin menu* (F6) only opens
   for the players you give the right to: see [below](#give-yourself-the-rights).
5. **Start the server.** It opens in its own window, and a shortcut waits on your Desktop. `help` lists the commands, `quit` stops it.

### Without a window

For a script, a host, or several servers on one machine. The same file, from PowerShell:

```
$p = Start-Process .\macca-server-installer-<version>.exe '--install --folder "D:\My server" --name "My server" --port 30121 --public' -Wait -PassThru -NoNewWindow
$p.ExitCode
```

- `--folder` holds everything: the program in `artifacts\<version>`, your data in `server-data`. The same command with a newer installer updates the server and changes nothing in your data.
- `--public` listens on every address of the PC; without it, only this PC can join. `--firewall` opens the port in Windows: run PowerShell as administrator.
- `--resources macca,admin-menu,examples` places what you name. Without it, nothing.
- `--start` starts the server afterwards. `--help` lists the rest.
- It answers `0` when the server is installed, `1` when it is not, `2` when an option is wrong, `3` when it is installed but the port, the shortcut or the start did not follow.

## On Linux

x86-64, glibc 2.31 or newer: Debian 11, Ubuntu 20.04 and later. Put the version you want in the first line.

```
V=0.6.3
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
`README.txt` says how to run it as a service.

## Before anything else

Move `data/RECOVERY-KEY.txt` off the machine: [keys.md](keys.md) says why.

## Join it

With *This PC*, Macca finds the server by itself while it runs. From another PC, go through [opening.md](opening.md), then [joining.md](joining.md).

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

## Give yourself the rights

At first nobody has any, not even you: no server command, no admin menu. Open `permissions.cfg`, in your data, and remove the `#` in front of these two lines:

```
add_principal identifier.ip:127.0.0.1 group.admin
add_ace group.admin command allow
```

Type `exec permissions.cfg` in the server's console: it reads the file again, without a restart. Whoever plays on the same PC as the server now has every command in the F8 console (try `restart hello`), and the admin menu with F6 if you installed it.

Put the `#` back before you open the server: behind a tunnel, every player seems to play on that PC. For yourself on another PC, and for anyone else, use the Macca identifier: [opening.md](opening.md).

## What next

[What a resource can do](../scripting/lua-api.md), [the same in JavaScript or TypeScript](../scripting/javascript.md), and the examples, in the `[examples]` folder of the server's resources.

## Update

- **Windows**: `quit`, then run the new installer and keep the same data folder. It only changes the program, and your Desktop shortcut starts the new version from then on. If other PCs join your server, click
  **Open the port…** again on the last screen (`--firewall` without a window): Windows let the version before through its firewall, not this one.
- **Linux**: `quit`, then the same commands with the new version, without `useradd`. `data/` is never in the archive.
