# Interactive relationship atlas

## Objective

Make the relationship graph easier to explore through a constellation-style presentation and contextual record inspection.

## Acceptance criteria

- IA-AC-01: Render real records as compact luminous nodes with short codes; distinguish dependencies from associations and structural coverage from test outcomes.
- IA-AC-02: Hover and keyboard focus reveal the full title and highlight immediate connections. Click or keyboard activation opens a dismissible inspector with existing record fields, related records and an edit link. Dragging does not open the inspector.
- IA-AC-03: Search by code or title and locate a matching typed record. Filters distinguish record types, structural gaps, outcomes and edge types. Focus highlights the selected neighbourhood at one to three hops. Clearing restores the full graph.
- IA-AC-04: For a selected requirement, use the existing impact analysis algorithm to highlight affected requirements and deduplicated linked tests. Handle missing records and failed requests without changing data.
- IA-AC-05: Preserve viewport controls, textual alternatives, keyboard interaction and responsive layout. Motion is optional and respects reduced-motion preferences.
- IA-AC-06: Existing graph and functional regression checks remain valid. No additional persistence or runtime dependencies are required.

The graph is a presentation of a loaded workspace snapshot. Reload after modifying records elsewhere. Impact analysis reads the current database snapshot; the graph reports an error if returned keys are absent from the displayed snapshot. The existing rendering limit remains unchanged.
