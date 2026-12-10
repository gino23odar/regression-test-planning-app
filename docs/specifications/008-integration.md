# Integrated workflow and demonstration data

FR-07 requires an export of the displayed regression plan; FR-08 requires reproducible fictional payment-workflow data. The existing management, coverage, impact and planning views remain the entry points for the workflow.

- Export a successful plan as UTF-8 CSV with a single header, ordered test rows, gap rows and affected-requirement rows (including classifications and paths). The export uses the same result values as the displayed report, not a new database query. A valid plan with no tests remains exportable. No download is shown for an empty or invalid selection.
- Quote CSV fields, double embedded quotation marks and preserve embedded commas and line breaks. Prefix formula-like user text with an apostrophe for safer spreadsheet opening; this protective transformation is intentional.
- The demo seed is an explicit command for an empty workspace. All fixture records and links are inserted in one transaction. A nonempty workspace is left unchanged, including a workspace containing only tests. Ordinary startup never reseeds data.
- The example contains six requirements, seven tests, nine links and four dependency edges. Two requirements have no tests; one requirement is independent of payment changes. All four latest outcomes are represented.

| ID | Acceptance scenario | Expected result |
|---|---|---|
| INT-AC-01 | Generate a plan and download it | Test ranks, affected codes, reasons, gaps and paths agree with the displayed result |
| INT-AC-02 | Export text containing commas, quotes, line breaks or formula-like prefixes | Valid quoted CSV; risky spreadsheet text prefixed |
| INT-AC-03 | Export a gap-only plan; submit invalid selection | Gap-only export available; invalid selection has no export |
| INT-AC-04 | Seed an empty database | Six requirements, seven tests, nine associations, four directed dependencies |
| INT-AC-05 | Repeat seed after edits or start normally | Existing data unchanged |
| INT-AC-06 | Failure during seeding | Entire fixture insertion rolled back |
| INT-AC-07 | Analyse R01 in demonstration workspace | Five affected requirements, six ranked tests, gaps R04 and R06; independent R05 excluded |
