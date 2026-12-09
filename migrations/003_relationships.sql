CREATE TABLE requirement_test_links (
    requirement_id INTEGER NOT NULL REFERENCES requirements(id) ON DELETE CASCADE,
    test_case_id INTEGER NOT NULL REFERENCES test_cases(id) ON DELETE CASCADE,
    PRIMARY KEY (requirement_id, test_case_id)
);

CREATE INDEX idx_requirement_test_links_test ON requirement_test_links(test_case_id);

CREATE TABLE requirement_dependencies (
    dependent_id INTEGER NOT NULL REFERENCES requirements(id) ON DELETE CASCADE,
    prerequisite_id INTEGER NOT NULL REFERENCES requirements(id) ON DELETE CASCADE,
    PRIMARY KEY (dependent_id, prerequisite_id),
    CHECK (dependent_id <> prerequisite_id)
);

CREATE INDEX idx_requirement_dependencies_prerequisite ON requirement_dependencies(prerequisite_id);
