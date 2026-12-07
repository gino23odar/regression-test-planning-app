CREATE TABLE requirements (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    code TEXT NOT NULL UNIQUE CHECK (length(trim(code)) > 0),
    title TEXT NOT NULL CHECK (length(trim(title)) > 0),
    description TEXT NOT NULL CHECK (length(trim(description)) > 0),
    criticality INTEGER NOT NULL CHECK (criticality BETWEEN 1 AND 3 AND typeof(criticality) = 'integer')
);
