# Conception review

Feedback received on 6 December 2026. The project scope, target
audience, risks, functional requirements and original UML views
were accepted as a basis for development.

The following changes were introduced in response to the
conception feedback.

| Review finding | Response | Status |
|---|---|---|
| Project plan needs specific dates consistent with development activity | [Dated project plan](project-plan.md) with planned milestones, actual completion dates and references to merged pull requests | Addressed |
| Quality requirements need concrete targets independent of solutions | [Measurable non-functional requirements](../requirements/non-functional.md) and separate [technology decisions](../architecture/technology-selection.md) | Addressed; outstanding acceptance activities tracked separately |
| Component responsibilities need textual explanation | [Component descriptions](../architecture/components.md) covering presentation, web, domain, persistence and configuration responsibilities | Addressed |
| Components need source code mapping | [Component mapping](../architecture/components.md) and revised [component diagram](../architecture/diagrams/components.puml) reflecting the implemented architecture | Addressed |
| Technology choices need rationale | [Technology selection](../architecture/technology-selection.md) documenting the rationale behind the selected technologies | Addressed |
| Testing needs concrete cases and unit tests | [Test catalogue](../testing/test-cases.md), [testing strategy](../testing/strategy.md), automated tests and [quality verification record](../testing/quality-verification.md) | Addressed; outstanding quality checks documented |
| Glossary needs more terms and alphabetical order | [Glossary](../requirements/glossary.md) expanded and organised alphabetically | Addressed |
| Presentation needs a title slide | Title slide in the development presentation | Addressed |

## Incorporation of conception feedback

The conception feedback was incorporated into the development
specifications, architecture documentation, project plan and
verification procedures.

No changes to the original functional scope were required.
The implementation retains the modular monolith architecture
defined during conception.

Outstanding non-functional acceptance activities are tracked
in the [requirements traceability matrix](../requirements/traceability.md)
and the [quality verification record](../testing/quality-verification.md).

Remaining limitations and finalisation activities are documented
in [known limitations and remaining work](technical-debt.md).

## Development review - 14 December 2026

Feedback received from Holger Klus following the development phase
submission.

The revised project planning and non-functional requirements were
positively acknowledged. The component descriptions and implementation
of unit tests were also positively received.

The tutor successfully accessed the GitHub repository. Evaluation of
the application implementation will form part of the final assessment.

The following improvements were requested before finalisation.

| Review finding | Corrective action | Status |
|---|---|---|
| The Phase 2 component diagram is less compliant with UML notation than the Phase 1 version. | Restore standard UML component symbols and rectangular boundaries using the PlantUML source. | Addressed |
| The relational data model should use a standard notation. | Render the existing E/R model with entities, primary keys, foreign keys and cardinalities. | Addressed |
| Technology selection remains vague regarding alternatives. | [Compare technologies and trade-offs](../architecture/technology-selection.md). | Addressed |
| The presentation of the testing approach is confusing due to numerous cross-references. | Consolidate testing levels, representative cases and observed results in the [verification report](../testing/verification-report.md) and the subsequent [final acceptance report](../testing/final-acceptance.md). | Addressed |

The component descriptions and source code mapping are retained.

No additional functional requirements were requested. The tutor
authorised progression to the finalisation phase.
