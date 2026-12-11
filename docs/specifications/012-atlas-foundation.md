# Relationship atlas foundation

## Objective

Provide a read-only visual representation of the existing requirement and test case relationships alongside the relationship management page.

## Acceptance criteria

- AT-AC-01: `/atlas` is accessible from the shared navigation and `/api/atlas` returns a current, consistent workspace snapshot.
- AT-AC-02: Every requirement and test case has a unique typed identifier, including unlinked records and records with identical numeric IDs or codes across types.
- AT-AC-03: Each stored dependency is represented from prerequisite to dependent; each test association is represented without a direction. Cycles and shared tests are preserved.
- AT-AC-04: The graph displays short codes, visually distinguishes node and edge types and reveals the full title on hover or keyboard focus.
- AT-AC-05: Users can fit, zoom, pan and drag nodes. The layout settles without continuous animation. A textual record and relationship list is available as an alternative to the graph.
- AT-AC-06: Empty workspaces, loading errors and workspaces above the interactive rendering limit have explicit messages. No records are silently discarded.
- AT-AC-07: Existing routes, data and analytical results remain unchanged; relevant HTTP and browser checks are run.

## Design

The endpoint reuses the transactional regression snapshot loader. A presentation-specific JSON representation separates requirement and test IDs using typed string keys. Dependencies follow the same direction as impact analysis. Coverage is structural: a requirement is covered if it has at least one associated test, independent of test outcome.

A locally served SVG renderer uses a bounded force calculation. Interactive rendering is limited to 300 nodes and 3,000 edges; the complete textual list remains available above this limit. No third-party runtime dependencies are introduced. The graph is a presentation of stored records, not a source of new relationships.

The detailed inspector, richer graph styling and advanced filters are separate enhancements.
