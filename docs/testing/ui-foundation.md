# UI foundation verification

These cases supplement the existing functional and quality catalogue. Expected results are not observed outcomes.

| ID | Procedure | Expected result |
|---|---|---|
| UI-001 | Request the overview and local CSS and JavaScript assets | HTTP 200, correct content types, shared navigation and skip link present |
| UI-002 | Open overview, requirement creation and the other workspace routes | One current navigation link with the appropriate destination |
| UI-003 | Switch to compact navigation, reload and return to full navigation | State is retained when storage is available, links retain accessible names |
| UI-004 | Resize to a narrow viewport, inspect overview and populated tables | No page-level horizontal overflow; wide tables scroll within their containers |
| UI-005 | Use keyboard navigation, skip link and compact toggle; enable reduced motion | Visible focus, usable controls and no non-essential transitions |
| UI-006 | Disable JavaScript and open the overview, requirement form and analysis pages | Navigation and server-rendered controls remain usable |
| UI-007 | Execute the existing Selenium scenario | CRUD, associations, dependencies, coverage, impact, ranking and CSV results remain correct |

UI-001 is covered by the foundation HTTP tests. UI-002–004 are partly exercised by the browser suite; responsive table behaviour and all destinations are also inspected manually. UI-005–006 require manual inspection. UI-007 is covered by the existing browser scenario. Run the configured Rust checks and use separate output paths for the new browser evidence so that the previous development baseline evidence is retained.

The independent usability and hosted security acceptance activities are not replaced by these checks.
