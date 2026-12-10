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
behavioural (a click with no approach path). The report it returned contained
all of these, none of which were flagged:

| Field in the report | Value | Why it contradicts "a person on a desktop" |
|---|---|---|
| `edge.asn` / `asnBad` | 396982 Google LLC / `false` | Cloud compute network, not a consumer ISP |
| `os.userAgent` | `... compatible; Claude-Agent/1.0 ...` | The client says it is an agent |
| `os.timezoneOffset` vs `edge.longitude` | 0 min vs Iowa (~UTC-6) | Clock is ~6 h off the IP's location |
| `os.timezone` | `""` | Every shipping browser returns an IANA zone |
| `os.languages` | `[]` | Browsers always report at least the UI language |
| WebGL / WebGPU / speech voices | none / none / 0 on desktop Linux | No GPU and no audio stack: headless or VM |
| `screenResolution` vs `availableScreenResolution` | equal | No taskbar or panel: bare virtual framebuffer |

The captured report is in `fixtures/agent_gcp_playground.json`, unchanged.

## Result

~~~
$ cargo run -q -- fixtures/agent_gcp_playground.json
engineRiskScore      55   (alert: false)
riskScoreWithChecks  100  (alert: true)
~~~

The user-agent token is the easiest thing to hide, so one test strips it.
The environment checks alone still put the same session over 70.

## Checks

| Code | Domain | Weight | Fires when |
|---|---|---|---|
| `NET_HOSTING_ASN` | network | 20 | ASN or AS name is a hosting/cloud provider and the engine's `asnBad` is not already true |
| `UA_DECLARED_AUTOMATION` | automation | 30 | UA contains a known agent/automation token |
| `TZ_GEO_MISMATCH` | consistency | 15 | `getTimezoneOffset()` differs from the IP longitude's solar offset by more than 3 h |
| `TZ_NAME_MISSING` | consistency | 10 | Intl time-zone name is an empty string |
| `LOCALE_LANGUAGES_EMPTY` | consistency | 15 | `navigator.languages` is `[]` |
| `DESKTOP_NO_RENDER_STACK` | vm | 20 | Desktop, no touch, and WebGL, WebGPU and speech voices are all absent |
| `SCREEN_NO_OS_CHROME` | vm | 5 | Desktop and available screen equals full screen |

### False-positive guards

- A missing field skips its check. It never counts as evidence (`{}` yields no findings).
- The 3 h time-zone tolerance covers the largest legal gaps between clock time
  and solar time plus DST. Kashgar (Beijing time, ~3 h off solar) is a test case and stays quiet.
- `NET_HOSTING_ASN` stands down when the engine already flagged the ASN, so it is never counted twice.
- Touch devices and `mobile: true` are never treated as desktops, so Android
  ("Linux armv8l") does not trip the GPU or screen checks.
- `SCREEN_NO_OS_CHROME` is weighted 5 because auto-hidden taskbars produce the same values on real machines.
- `fixtures/human_nairobi_synthetic.json` is a hand-written control (a Windows
  laptop on a Kenyan home ISP) and must produce no findings.

## Limits

- Weights are my estimates, not tuned on production traffic. They should be set from labelled sessions.
- The hosting ASN list is short and hand-checked. A deployment would load a maintained feed.
- The agent fixture is one session. The human fixture is synthetic.

## Run

~~~
cargo test
cargo run -- <report.json>
~~~

MIT licensed.
