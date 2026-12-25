# 08: Run HITL real-world verification checklist

Type: task
Status: open
Blocked by: 01

## Question

Execute the manual checks that cannot be simulated in a headless container and record concrete pass/fail outcomes and any bugs surfaced:

1. **0.10.50 demo compatibility**: play exported 0.7→0.6 copies and `record6` demos in the graphical DDNet client and older Teeworlds 0.6 players.
2. **Public servers & redirect**: connect to live public DDNet 0.6 and 0.7 servers (including a server sending `NETMSG_REDIRECT` with **Dummy**, and a 0.7 race server verifying finish-to-chat and kill suppression).
3. **Low-FPS input parity**: compare `late` input counts and feel at 30 / 60 / 144 FPS against graphical DDNet under identical Gamescope / GPU conditions, including render stalls.
4. **Multi-machine LAN broadcast**: verify 0.6 and 0.7 LAN discovery across ≥ 2 physical machines on the same network.
