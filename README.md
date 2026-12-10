# envcheck

Environment contradiction checks for device-identity reports.

Each check compares two things a report says about the same visitor and fires
only when they cannot both be true for an ordinary person on an ordinary
machine. Findings use the shape `{ code, domain, weight, detail }`, so they
can be added straight into an existing weighted score.

## Why

I opened a public device-identity playground from an automated browser agent
running in a Google Cloud datacenter. The engine scored the session **55/100**
against an alert threshold of **70**, so it passed. Its only strong finding was
behavioural (a click with no approach path). The report it returned also
contained these, none of which were flagged:

| Field in the report | Value | Why it contradicts "a person on a desktop" |
|---|---|---|
| `edge.asn` / `asnBad` | 396982 Google LLC / `false` | Cloud compute network, not a consumer ISP |
| `os.userAgent` | `... compatible; Claude-Agent/1.0 ...` | The client says it is an agent |
| `os.timezoneOffset` vs `edge.longitude` | 0 min vs Iowa (~UTC-6) | Clock is ~6 h off the IP's location |
| WebGL / WebGPU / speech voices | none / none / 0 on desktop Linux | No GPU at all: headless or VM |

The captured report is in `fixtures/agent_gcp_playground.json`, unchanged.

## Result

~~~
$ cargo run -q -- fixtures/agent_gcp_playground.json
engineRiskScore      55   (alert: false)
riskScoreWithChecks  100  (alert: true)

$ cargo run -q -- fixtures/human_brave_linux_real.json
newFindings          []
~~~

The user-agent token is the easiest thing to hide, so one test strips it.
The three environment checks alone still put the same session over 70.

## Checks

| Code | Domain | Weight | Fires when |
|---|---|---|---|
| `NET_HOSTING_ASN` | network | 20 | ASN or AS name is a hosting/cloud provider and the engine's `asnBad` is not already true |
| `UA_DECLARED_AUTOMATION` | automation | 30 | UA contains a known agent/automation token |
| `TZ_GEO_MISMATCH` | consistency | 15 | `getTimezoneOffset()` differs from the IP longitude's solar offset by more than 3 h |
| `DESKTOP_NO_RENDER_STACK` | vm | 20 | Desktop, no touch, and WebGL, WebGPU and speech voices are all absent |

## Tested against a real person, and what that removed

The first version had three more checks: empty Intl time-zone name, empty
`navigator.languages`, and available screen equal to full screen. A real
session from a person's own laptop (Brave on Linux, Nairobi) showed all three
as well, so they do not separate people from agents in this report and were
removed. That session, reduced to the fields envcheck reads and with the IP
removed, is `fixtures/human_brave_linux_real.json`. It must produce no
findings, including when the touchscreen is ignored and it is treated as a
plain desktop.

The same real session showed why `DESKTOP_NO_RENDER_STACK` needs all three
signals: that laptop had no WebGPU and no speech voices, but it did have WebGL.

## Other false-positive guards

- A missing field skips its check. It never counts as evidence (`{}` yields no findings).
- The 3 h time-zone tolerance covers the largest legal gaps between clock time
  and solar time plus DST. Kashgar (Beijing time, ~3 h off solar) is a test case and stays quiet.
- `NET_HOSTING_ASN` stands down when the engine already flagged the ASN, so it is never counted twice.
- Touch devices and `mobile: true` are never treated as desktops, so Android
  ("Linux armv8l") does not trip the render-stack check.

## Limits

- Weights are my estimates, not tuned on production traffic. They should be set from labelled sessions.
- The hosting ASN list is short and hand-checked. A deployment would load a maintained feed.
- One captured agent session and one real human session. `human_nairobi_synthetic.json` is a hand-written extra control.

## Run

~~~
cargo test
cargo run -- <report.json>
~~~

MIT licensed.
