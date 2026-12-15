# TestPilot - User manual

Phase 3  User manual

TestPilot helps QA engineers and developers trace requirement changes, identify missing test associations and prepare an ordered regression plan. It manages one workspace; it does not execute tests or guarantee release safety.

## 1. Getting started and managing records

### Open the workspace

For a local installation, open **http://127.0.0.1:8080** (or the configured port). For the hosted demonstration, open [TestPilot on Railway](https://web-based-req-and-trace-risk-based-reg-plan.up.railway.app) and enter the shared demonstration credentials supplied privately with the assessment in the browser prompt. Use the exact HTTPS address. No local installation is required. The Overview page displays live requirement, test and structural coverage statistics. Use the navigation menu to open the following pages:

| Page | Purpose |
|---|---|
| Overview | Workspace statistics and workflow entry points. |
| Requirements | Create, edit, delete, search and filter requirements. |
| Test cases | Maintain test steps, expected results and latest outcomes. |
| Relationships | Link tests and define requirement dependencies. |
| Atlas | Explore the relationship graph interactively. |
| Coverage | Identify covered and uncovered requirements. |
| Change impact | Identify affected requirements and explanatory paths. |
| Regression planner | Rank affected tests and export the plan. |

![Overview and workflow navigation](../images/dashboard.png)

### Create or edit a requirement

1. Open **Requirements** and select **New requirement**.
2. Enter a unique Code, Title, Description and Business criticality (1 = low, 2 = medium, 3 = high).
3. Select **Save requirement**. To modify a record later, use its Edit link.
4. Use the Delete link and confirmation page only when removal is intended. Deleting a requirement removes its related links and dependency edges, not the other records.

### Create or edit a test case

1. Open **Test cases** and select **New test case**.
2. Enter a unique Code, Title, Test steps and Expected result.
3. Select the Latest outcome: Not run, Pass, Fail or Blocked. Save the test case.
4. After manually executing a test outside TestPilot, edit the record to update its outcome. Only the latest outcome is retained. Deleting a test removes its requirement associations.

Use Search records and the coverage or outcome filters in the management lists to find existing entries. Clear filters to restore the list.

## 2. Connecting requirements and exploring the Atlas

### Associate a test with a requirement

1. Open **Relationships** and locate **Requirement-to-test links**.
2. Select the Requirement and Test case, then select **Link test case**.
3. Repeat for other relevant pairs. A test can be linked to several requirements. Duplicate pairs are rejected.
4. To remove a link without deleting either record, use **Unlink** in the existing links table.

### Define requirement dependencies

In **Requirement dependencies**, select Dependent requirement (A) and Depends on (B), then select **Add dependency**. This means A depends on B: a change to B may affect A. Use **Remove** to delete an existing dependency. Self-dependencies and duplicate pairs are rejected; cycles between distinct requirements are permitted.

### Explore the relationship Atlas

Open **Atlas** to explore the current requirements and test cases. Solid arrows point from prerequisites to dependent requirements; dashed lines represent test associations.

- Hover over or focus a node to reveal its title; select a node to inspect its record and associated relationships.
- Use Find a record, Matches and **Locate** to find a record by code or title.
- Filter Nodes and Edges; select a record, enable Focus and choose a Depth of one to three hops to inspect its neighbourhood.
- For a requirement, select **Highlight change impact** in the inspector to visualize affected requirements.
- Use **Open record** to navigate to the underlying management view. Use Fit, zoom controls, dragging and Reset layout to adjust the graph; Clear view resets the current exploration.

![Relationship Atlas](../images/atlas.png)

![Atlas record inspector and impact highlighting](../images/atlas-inspector.png)

Graph exploration is read-only: layout, filters and highlights do not modify stored data. Reload the Atlas after modifying workspace records. JavaScript is needed for interactive rendering. The text view remains available above 300 nodes or 3,000 relationships; the Relationships page remains usable without JavaScript.

## 3. Analysing changes and generating regression plans

### Review coverage

Open **Coverage** to identify requirements with and without linked tests. Structural coverage is the number of requirements linked to at least one test divided by the total number of requirements. With no requirements, coverage is N/A. A linked failed or blocked test still contributes to structural coverage; coverage is not a pass rate.

### Analyse the impact of a change

1. Open **Change impact**.
2. Select one or more requirements that have changed.
3. Select **Analyse impact**.
4. Review the changed requirements, directly and transitively affected dependents and explanatory paths. The engine avoids duplicate entries and terminates even when dependencies contain cycles.
5. Select **Generate regression plan** to use the same selection in the planner.

### Review and export the regression plan

Alternatively, open **Regression planner** directly, select the changed requirements and select **Generate regression plan**.

Each linked affected test appears once. The ranking uses the following rules in order:

1. Highest business criticality among the affected requirements linked to the test (3 before 2 before 1).
2. Latest outcome: Fail, Blocked, Not run, Pass.
3. Test code for deterministic ordering when the first two values are equal.

Review Ranked tests, Coverage gaps and Affected requirements. Ranking reasons and explanatory paths help explain why a test was selected or why an affected requirement lacks a test. Select **Download CSV** to save the displayed plan, reasons, coverage gaps and impact paths. Regenerate the plan after changing records or relationships so it represents the current workspace.

![Regression plan](../images/regression-plan.png)

The plan is advisory. Missing or incorrect links can result in incomplete analysis. Review the relationships and gaps before deciding which tests to execute.

## 4. Demonstration walkthrough

The provided fictional payment fixture contains six requirements and seven tests. These records represent a sample testing workspace, not a working payment-processing system. The following results apply to the original, unmodified fixture.

### Evaluate a payment authorization change

1. Open Overview or Coverage. Structural coverage should be **66.7%** (four of six requirements linked to tests).
2. Open Regression planner, select **R01 - Authorise payment** and select Generate regression plan.
3. Review the five affected requirements: R01, R02, R03, R04 and R06. R05 is unrelated to this selection.
4. Inspect the gaps **R04** and **R06**; they have no linked tests. Compare the displayed ranking with the table below.
5. Select Download CSV to export the plan. Optionally open Atlas and highlight the change impact of R01 to view the same declared dependencies.

| Rank | Test | Criticality | Outcome | Affected requirements |
|---:|---|---:|---|---|
| 1 | T01 | 3 | Fail | R01 |
| 2 | T03 | 3 | Blocked | R01, R02 |
| 3 | T02 | 3 | Pass | R01 |
| 4 | T07 | 2 | Fail | R02, R03 |
| 5 | T04 | 2 | Not run | R02 |
| 6 | T05 | 2 | Pass | R03 |

T06 is not part of this plan. A test can rank above a failed test when its affected requirement has a higher criticality.

### Working safely in the demonstration workspace

Use fictional records only. The application stores changes in the workspace database. If evaluating a shared hosted demonstration, avoid deleting or modifying existing sample records unnecessarily. Remove temporary records after testing. The demonstration seed does not overwrite a nonempty workspace.

TestPilot does not provide automated test execution, a complete execution history, multi-project management or individual user accounts. For local installation and troubleshooting, refer to the [installation manual](installation.md). If authentication fails, check the credentials provided separately; if a hosted modification is rejected with HTTP 403, return to the canonical HTTPS address. The recorded evaluation browsers are Chrome and Firefox.

Repository: https://github.com/gino23odar/regression-test-planning-app
