# Development release verification

## Objective

Verify the completed workspace and prepare a versioned development release without changing the original functional scope or acceptance targets.

## Acceptance criteria

- RV-AC-01: Formatting, configured lint rules, unit and integration tests and release build pass.
- RV-AC-02: The complete browser scenario is executed and actual browser versions and outcomes are recorded.
- RV-AC-03: The Atlas renders 300 nodes and 500 edges, and the 301-node fixture exposes its complete textual fallback. Observed load-to-ready durations are recorded separately from the HTTP benchmark.
- RV-AC-04: Visible form control names, keyboard navigation, focus and reduced motion are reviewed; any remaining usability acceptance activities are identified.
- RV-AC-05: The original 30-run impact benchmark and three restart checks are repeated and documented.
- RV-AC-06: Clean container installation and record persistence are verified; repository credential review and outstanding hosted access checks are documented.
- RV-AC-07: Actual verification evidence, project milestones, component mapping, traceability and release version are consistent.

The Atlas timing measurement is supplementary and has no new numerical acceptance threshold. Chromium results do not replace the specified Google Chrome results. Independent usability and hosted security checks cannot be marked complete without observed evidence.
