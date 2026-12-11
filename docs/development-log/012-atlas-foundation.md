# Relationship atlas foundation

I introduced a read-only Atlas page alongside relationship management. The graph endpoint reuses the transactional regression snapshot loader, with separate typed keys for requirements and tests. The representation preserves isolated records, shared tests and cycles. Dependency arrows follow the direction of potential impact.

The browser renders a bounded force layout using SVG and local JavaScript. Short codes remain visible and full titles appear on hover or keyboard focus. Fit, zoom, pan and node dragging are presentation operations only. A text view exposes the records and relationships without requiring graph interaction. Above the interactive rendering limit, the complete text view remains available.

No schema, ranking or impact algorithm changes were required. The design leaves detailed inspection and advanced visual controls for a subsequent enhancement.

## Verification

Local verification was performed on 11 December 2026.

| Check | Result |
|---|---|
| Rust formatting | Passed |
| Clippy | Passed without warnings |
| Unit tests | 31 passed |
| Integration tests | 66 passed |
| Total automated tests | 97 passed, 0 failed, 0 ignored |
| Atlas HTTP tests | 3 passed |
| Release build | Passed |
| Firefox 158.0 | Passed |
| Chromium | Blocked by browser startup failure |
| Empty workspace startup | Passed |

The Atlas HTTP tests verified endpoint and asset availability, empty graph handling, read-only access, typed identifiers, dependency direction, cyclic relationships, shared tests and isolated records.

The Firefox browser scenario successfully verified the shared UI, Atlas interactions and existing functional workflows, including requirement and test case management, relationships, coverage, change impact analysis, regression planning and CSV export.

The regression plan retained the expected ranking order: T01, T03, T02, T07, T04 and T05.

Chromium terminated during WebDriver session initialization following a 60-second renderer timeout. No application interaction occurred in this session. Chromium compatibility therefore remains unverified for this increment and requires another verification attempt.

The application also started successfully using a separate empty workspace database.

## Remaining work

Further visual refinement, detailed node inspection and advanced graph controls remain outside the scope of this increment. Chromium verification and final release acceptance checks remain outstanding.

## Supporting documentation

- [Atlas foundation specification](../specifications/012-atlas-foundation.md)
- [Atlas verification cases](../testing/atlas-foundation.md)
- [Browser verification](../testing/browser-verification.md)
- [Requirements traceability](../requirements/traceability.md)
- [Architecture and component mapping](../architecture/components.md)