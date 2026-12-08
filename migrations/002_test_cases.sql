CREATE TABLE test_cases (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE CHECK (length(trim(code)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    steps TEXT NOT NULL CHECK (length(trim(steps)) > 0),
    expected_result TEXT NOT NULL CHECK (length(trim(expected_result)) > 0),
    status TEXT NOT NULL DEFAULT 'not run' CHECK (status IN ('not run', 'pass', 'fail', 'blocked'))
);
