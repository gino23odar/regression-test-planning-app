# Relationship management

The third migration completes the four-table workspace schema. Both relationship tables use composite keys and cascading foreign keys. The dependency direction is stored explicitly as dependent and prerequisite IDs. Self-dependencies are rejected while cycles between distinct requirements are permitted.

The relationship page handles adding and removing links with POST requests. Constraint failures return readable validation feedback. Existing requirements and test case lists display their associations using the same stored relationship pairs. The deletion confirmation pages explain that related links are removed. The repository deletion statements remain unchanged because SQLite performs the cleanup atomically.

The migration tests for the earlier management features now expect schema version 3. The relationship suite covers many-to-many links, direction, constraints, endpoint deletion, upgrade and restart, and the HTTP workflow. The prior management increment was merged after a successful Rust CI run. Execution results for the relationship increment have not yet been recorded.

Coverage, impact analysis and regression planning are not yet available. Hosted verification remains outstanding.
