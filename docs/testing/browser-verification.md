# Browser and usability verification

The core scenario is executed against the installed Google Chrome and Mozilla Firefox through Selenium WebDriver. Each browser receives its own freshly seeded database. Browser and driver setup may require network access. The script records browser versions and actual outcomes; a driver setup failure is not a successful browser test.

The browser checks cover requirement and test case creation, editing and deletion, links and dependency creation/removal, coverage, impact, regression ranking and CSV download. Results are saved locally as JSON. The fixture uses fictional data only. The browser suite also checks active navigation, the compact sidebar preference and narrow-viewport overflow. Chromium can be selected as an additional browser; its results are reported separately from Google Chrome. See [UI foundation verification](ui-foundation.md).

## Independent usability procedure (TC-020)

A consenting first-time representative QA engineer or developer receives a seeded workspace and the task: identify the regression tests affected by a change to R01, review the result and download the plan. Start timing when the participant receives the task and stop when the CSV is downloaded. Do not provide navigation instructions. Record elapsed time, completion, any help and observed difficulties without identifying the participant. Inspect visible labels and accessible names of interactive controls separately. A developer self-test does not satisfy this criterion.

## Atlas foundation

The browser suite also verifies the seeded Atlas node and edge counts, dependency direction markers, uncovered nodes, keyboard-focus title, zoom/reset and text view. See [Atlas verification](atlas-foundation.md) for additional manual cases.

## Interactive Atlas

The browser scenario also checks record inspection, search, neighbourhood focus, node and edge filters and impact highlighting. See [interactive Atlas verification](interactive-atlas.md) for additional manual cases. The supplementary Chromium startup failure from the foundation increment is retained as historical evidence. The required Chrome and Firefox scenarios passed final verification.

## Workspace presentation

The browser suite checks live dashboard values, combined local list filters, empty matches, reset behaviour and narrow layouts across the management and analysis pages. See [workspace presentation verification](workspace-redesign.md).

The supplementary [release UI checks](release-verification.md) exercise the synthetic 300-node Atlas, oversized fallback and sampled accessible names.

See the [final acceptance report](final-acceptance.md) and [usability record](evidence/final-acceptance/usability.md) for the final observed results.
