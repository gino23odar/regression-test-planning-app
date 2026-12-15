# Usability verification

Date: 15 December 2026  
Requirement: NFR-01 (TC-020)  
Acceptance criterion: FIN-AC-05

## Representative-user walkthrough

I asked three QA engineers with different levels of experience to
complete the planned regression planning task. The task was to select
R01 as a changed requirement in the demonstration workspace, review
the resulting regression plan and export it as CSV.

The original usability target is for at least one first-time
representative user to complete this task within 120 seconds without
external instructions or configuration beyond demo access.

I recorded the completion times and replaced participant initials
with anonymous participant identifiers in this report.

| Participant | QA experience | Completion time | Task completed | Within 120 s |
|---|---|---:|---|---|
| P1 | Senior | 58 s (0:58) | Yes | Yes |
| P2 | Semi-senior, 3 years | 94 s (1:34) | Yes | Yes |
| P3 | Junior, 1 year | 141 s (2:21) | Yes | No |

All three participants completed the task. Two of the three completed
it within the original time limit. The median time was 94 seconds
and the mean was approximately 97.7 seconds. The junior participant
exceeded the target by 21 seconds. No other difficulties were reported.

The individual browser and operating system used during the walkthrough
were not recorded in the supplied results. The timing record also does
not explicitly record first-time status, absence of guidance or
consent for each participant. The observed times satisfy the numerical
target, but these conditions need to be confirmed before treating
the walkthrough as full evidence of the independent first-use criterion.

## Accessible-name inspection

I repeated the automated accessible-name inspection as part of the
final release UI verification. The results are recorded in
[release-ui.json](release-ui.json).

| Item | Observed result |
|---|---|
| Browser | Firefox 158.0 |
| Routes sampled | 14 |
| Visible controls inspected | 765 |
| Controls without an accessible name | 0 |
| Automated accessible-name sample | Pass |

The sample covers the dashboard, requirement and test case management
forms, delete confirmations, relationships, coverage, impact and
regression pages, and the Atlas.

This check verifies the presence of accessible names in the recorded
sample. It is not a comprehensive accessibility audit of every possible
interface state.

## Conclusion

FIN-AC-05 was evaluated. All three participants successfully completed
the workflow, two met the timing target, and the automated
accessible-name sample passed. Full confirmation of NFR-01 depends
on the first-use and independent-completion conditions described above.

The junior participant's completion time is an opportunity to improve
onboarding and discoverability for less experienced users. The small
sample does not establish a general relationship between experience
and task completion time, and the original 120-second target remains
unchanged.
