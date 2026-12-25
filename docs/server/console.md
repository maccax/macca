# The web console

Your server has a page of its own: is it running, who is slow, what did it say, restart it. It keeps working when the server is stopped or has crashed, because the watchdog holds it, not the server.

## Opening it

**On Windows**, double-click the **Console** shortcut on the desktop while the server runs. Without the shortcut, `macca-server.exe --console`, run from your data folder, does the same.

**On Linux**, with the account that runs the server:

```
sudo -u macca /opt/macca-server/start.sh --console
```

It prints a link that works once, for five minutes, and opens it when the machine has a screen. A rented machine has none. On your own computer, open a tunnel to it, leave it open, then paste the link in your browser:

```
ssh -L 40120:127.0.0.1:40120 your-machine
```

Keep the same number on both sides: the page only answers to its own address.

There is no password. The link proves that you are on the machine, with the account that runs the server. The page then stays open for as long as you want.

A server that runs as a service has no window to type in: this page is its console. In a container, the page listens inside the container only: start it with the network of the machine (`--network host`) to open it from there.

## When the server stops

- **Stop** (or `quit`, typed on the page) stops the server and keeps the page: start it again from there. `quit` in the window of the server ends everything, as before.
- **It crashed**: it comes back five seconds later, and the page says so with the report. After more than five crashes in ten minutes it stays stopped, until you start it from the page.
- **A setting is wrong**: the server does not start. The console of the page shows what it said. Fix it, then press **Start**.

The last two need the page to be open. With nobody looking, the program ends with an error code, so that your own service or script can react.

## Who can reach it

Nobody else. The page listens on `127.0.0.1:40120`: this machine only, never the Internet. There is no port to open, and no rule to add in your firewall.

| Setting, in `config_sv.cfg` | |
|---|---|
| `set console_port 40120` | The port. `0` closes the console. Two servers on one machine need two ports. A change counts from the next start of the program: restarting the server from the page is not enough. |

`--no-watchdog` has no web console: nothing would hold it while the server is stopped.

## Why is my server slow?

Open **Resources**. The top says whether your resources are to blame at all: the share of the time they take, and their share of what goes to the players. Below, the heaviest comes first.

Choose one and press **Find out why**. For ten seconds the server notes everything this resource does, then the page names the line of script, the event, and something to try. The same thing in the console: `why garage`.

- **Average** is its time in each tick; a tick happens 60 times per second, or what `scripting_serverTickRate` says. Above 2.5 ms, it slows the others down.
- **Longest** above 10 ms is a hitch every player feels.
- **Sent per s** counts every player it was sent to: 2 KB to two hundred players is 400 KB.

More in [Finding what is slow](../scripting/measuring.md).

## What it does not do

It does not browse the folders of the machine, install a resource from the Internet, or run a command of Windows or Linux. Someone who steals the session of an administrator gets your server, not your machine.

Everything done here is written in **Journal**, crashes included, and kept for at least thirty days in `data/logs/console-<month>.jsonl`. The reports of the last five crashes are in `data/logs/crashes`. The values of `secrets.cfg` are masked in both, as they are in the console.
