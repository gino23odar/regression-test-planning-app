# Architecture diagrams

The diagrams describe the implemented TestPilot architecture and
relational database schema.

## Use-case diagram

The use-case diagram defines the system boundary, its actors and the
main interactions supported by the application.

- [PlantUML source](use-case.puml)
- [Rendered diagram](use-case.svg)

## Component diagram

The component diagram describes the modular monolith and its
dependencies using UML component notation.

The responsibilities and source locations of the individual components
are documented in the [component mapping](../components.md).

- [PlantUML source](components.puml)
- [Rendered diagram](components.svg)

## Entity-relationship diagram

The E/R diagram represents the four business tables introduced by the
SQLite migrations. It includes primary keys, foreign keys, unique keys
and relationship cardinalities.

The requirement dependencies table references requirements twice,
representing the dependent and prerequisite roles.

Additional constraints are described in the
[data model documentation](../data-model.md).

- [Mermaid source](data-model.mmd)
- [Rendered diagram](data-model.svg)

## Rendering

PlantUML diagrams can be generated with:

```sh
plantuml -tsvg docs/architecture/diagrams/components.puml
plantuml -tsvg docs/architecture/diagrams/use-case.puml
```

## Hosted deployment diagram

The deployment diagram describes the Railway public networking
endpoint, application container and persistent SQLite volume.

The container entrypoint establishes volume permissions when necessary
and executes the Rust application under an unprivileged user.

- [PlantUML source](deployment.puml)
- [Rendered diagram](deployment.svg)

The deployment diagram can be generated with:

    plantuml -tsvg docs/architecture/diagrams/deployment.puml