#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub description: String,
    pub criticality: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequirementInput {
    pub code: String,
    pub title: String,
    pub description: String,
    pub criticality: u8,
}

impl RequirementInput {
    pub fn parse(
        code: &str,
        title: &str,
        description: &str,
        criticality: &str,
    ) -> Result<Self, &'static str> {
        let (code, title, description) = (code.trim(), title.trim(), description.trim());
        if code.is_empty() || title.is_empty() || description.is_empty() {
            return Err("Code, title and description are required.");
        }
        let criticality = criticality
            .trim()
            .parse::<u8>()
            .ok()
            .filter(|value| (1..=3).contains(value))
            .ok_or("Criticality must be between 1 and 3.")?;
        Ok(Self {
            code: code.to_owned(),
            title: title.to_owned(),
            description: description.to_owned(),
            criticality,
        })
    }
}
