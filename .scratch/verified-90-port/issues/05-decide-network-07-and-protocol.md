# 05: Decide network, 0.7 settings/votes, and protocol extension scope

Type: grilling
Status: open
Blocked by: 01, 02

## Question

Using findings from [02: Research DDNet checksum protocol and 0.7 Sv_ServerSettings/Sv_GameMsg gaps](./02-research-protocol-checksum-and-07.md) and the verification bar from [01: Define In-Scope Core cutoff and Verified Group criteria](./01-in-scope-registry-cutoff.md):

1. Do we implement `NETMSG_CHECKSUM_REQUEST`/`RESPONSE`/`ERROR` in **In-Scope Core**, or mark checksum & `MyOwn*` examples as `Out of scope`?
2. What exact 0.7 `Sv_ServerSettings` / `Sv_GameMsg` behaviors (including **Dummy** sync and UI button enable/disable states) must land in the next networking `/to-spec`?
3. How do we close `NETMSG_REDIRECT` verification (real redirecting server vs local test harness reproducing server-initiated redirect for main + **Dummy**)?
