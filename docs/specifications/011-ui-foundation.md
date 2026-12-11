# Modern UI foundation

## Objective

Improve the presentation of the existing workspace and establish a shared visual foundation for further relationship visualisation. The application retains server-rendered pages and the existing functional behaviour.

## Scope

- Shared navigation, workspace header and application layout.
- Dark visual theme with reusable design tokens, typography, controls, tables and cards.
- Compact navigation with accessible labels and an optional browser-local preference.
- Responsive layouts, visible keyboard focus and reduced-motion support.
- Local JavaScript and inline icons without external runtime dependencies.

## Acceptance criteria

| ID | Criterion |
|---|---|
| UI-AC-01 | All seven existing workspace destinations are reachable through the shared navigation. |
| UI-AC-02 | The current destination is indicated for overview, list, form and analysis routes. |
| UI-AC-03 | Navigation can be switched between full and compact modes without losing accessible names or access to routes. |
| UI-AC-04 | All existing pages use the shared theme, with visible focus and no page-level horizontal overflow at a 390 CSS pixel viewport. Wide tables scroll within their own containers. |
| UI-AC-05 | Existing form actions, labels, field names, element IDs and analysis results remain unchanged. |
| UI-AC-06 | Core navigation and forms remain usable without JavaScript. Reduced-motion preferences disable non-essential transitions. |
| UI-AC-07 | Formatting, lint, tests and release build pass; existing browser scenarios and new navigation checks are executed. |

## Exclusions

No graph data endpoint or graph rendering is included in this increment. The domain, persistence, database schema and regression ranking policy are unchanged. The existing functional and non-functional acceptance targets remain in force.
