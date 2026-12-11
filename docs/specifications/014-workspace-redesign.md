# Workspace presentation refinement

## Objective

Apply a consistent workspace design to the management and analysis pages. The overview displays current workspace statistics using the existing coverage calculation. The Atlas remains available through the shared navigation.

## Acceptance criteria

- WR-AC-01: The overview displays actual requirement and test totals, structural coverage, coverage gaps and the latest outcome counts. An empty workspace has no applicable coverage percentage.
- WR-AC-02: Requirements and test cases support local text search and coverage or outcome filtering. Clearing the controls restores every row; filtering does not mutate records.
- WR-AC-03: Editors, deletion confirmations and relationship management retain their existing actions, input labels and validation behaviour.
- WR-AC-04: Coverage, impact and regression results use consistent panels, readable tables and clear status or priority indicators. Ranking, paths and CSV content are unchanged.
- WR-AC-05: Existing navigation and server-rendered workflows remain available without JavaScript. Controls wrap on narrow screens and wide tables scroll locally.
- WR-AC-06: The existing Atlas and functional scenarios continue to pass the configured verification checks.

## Exclusions

No database migration, new analytical algorithm, external frontend dependency or new persistence behaviour is introduced. List filtering operates on the currently rendered workspace records. Independent usability evaluation and final hosted verification remain separate activities.
