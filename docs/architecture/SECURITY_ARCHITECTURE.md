# Security and privacy architecture

**Status:** APPROVED by the owner on 2026-12-25 · **Phase:** 1 · **Date:** 2026-12-25

The most likely danger is PhClean's own mistake, not an attacker. The design protects against both.

## Trust boundaries

```mermaid
flowchart LR
  subgraph U["Untrusted data"]
    N["File names, file content,<br/>folder structure"]
  end
  subgraph W["Low trust"]
    I["Interface in the web view"]
  end
  subgraph E["Trusted, normal user rights"]
    A["Command checks"] --> C["Engine and policy"]
    C --> D[("Local database")]
  end
  subgraph O["System"]
    F[("Files")]
    T["Trash"]
  end
  N --> C
  I -->|"fixed list of commands"| A
  C --> F
  C --> T
```

There is no part with administrator rights and no network service.

## Threats

| ID | Threat | Protection | Risk |
|---|---|---|---|
| T-01 | A rule or bug selects an important file | Default refuse, two independent place checks, preview, Trash | R-01 |
| T-02 | A folder is swapped for a link during cleaning | Open folder handles, identity checks, staging | R-02 |
| T-03 | A scan is led outside its area through links or mounts | Links and mounts are never entered | R-07 |
| T-04 | A file name contains markup, shell characters, control characters or text that reverses direction | No shell exists in the app. Names are shown as text, with special characters made visible | R-09 |
| T-05 | A fault in the interface asks for dangerous things | IDs only, single-use plans, policy in the engine, system dialog for permanent deletion | R-09 |
| T-06 | A changed local database redirects "put back" | Every stored path passes the policy again before use | R-02 |
| T-07 | A harmful image attacks the preview | Few formats, size limits, no vector formats, no documents | R-09 |
| T-08 | A dependency or build is tampered with | See supply chain | R-08 |
| T-09 | A test removes real files | Test mode refuses every path outside a marked temporary folder | R-06 |
| T-11 | A file beside the program, for example in "Downloads", has the name of a library or program of Windows | Libraries come only from the folder of Windows, and programs of Windows are started with their full path | R-08 |
| T-10 | Exported reports reveal private names | Home folder shortened, option to hide paths | |

**Not a goal:** stopping a harmful program that already runs as the same user. It can delete the user's files without PhClean. PhClean only makes sure that it adds no new power, which is why it has no administrator rights.

## Interface

- The web view loads only files packaged with the app. The content policy blocks remote content, inline scripts and `eval`.
- Tauri [allows an app's own commands to every window by default](https://v2.tauri.app/security/capabilities/). PhClean therefore lists its commands in the build script and grants them to the main window only.
- No plugin gives the interface files, a shell or the network. The asset protocol is off.
- Every command checks its input: unknown fields, sizes, ranges, and whether the ID belongs to the current scan.
- Developer tools are off in release builds.

## Privacy

| Data | Where | How long |
|---|---|---|
| Scan results with names | Memory | Until the app closes |
| Totals of the last scan | Local database | Until the next scan |
| Cleaning history with paths | Local database | 90 days by default, adjustable, one button to delete |
| Technical log without paths | Local database | 30 days by default, adjustable, can be off |
| File content, hashes | Never stored, except hashes in an export the user makes | |

**Network:** none. The user's browser opens one of three fixed pages when the user asks for it ([decision 0016](../decisions/0016-details-from-the-packages.md)).

## Supply chain

1. Few dependencies, exact versions, lock files in the repository.
2. Automatic license and weakness checks for every change and once a week.
3. Automatic checks use actions pinned to a commit, with read-only rights by default.
4. Releases are built by the public workflow, with SHA-256 checksums and a build attestation.
5. The owner publishes each release. PhClean never downloads or installs anything itself.

## Security tests

All of them run since Phase 8, see the [report](../project/test-reports/2026-12-26-full-test.md).

| Area | Tests |
|---|---|
| Links | Symbolic links, junctions, mount points, loops, link to parent, link to system folder |
| Races | Swap file, folder or parent for a link during cleaning, repeated 100,000 times |
| Names | `..`, empty, very long, invalid Unicode, right-to-left marks, new lines, device names, trailing dots and spaces |
| Policy | Every protected place on each system, in every spelling, through every tool |
| Commands | Random and hostile input to every command |
| Files | Changed, locked, sparse, compressed, cloud-only, hard-linked |
| Rights | Started as administrator, read-only folders, denied folders |
