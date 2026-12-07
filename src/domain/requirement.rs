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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_valid_fields() {
        let input =
            RequirementInput::parse(" R1 ", " Authorise payment ", " Validate card ", "3").unwrap();
        assert_eq!(input.code, "R1");
        assert_eq!(input.title, "Authorise payment");
        assert_eq!(input.description, "Validate card");
        assert_eq!(input.criticality, 3);
    }

    #[test]
    fn rejects_blank_fields() {
        for (code, title, description) in [
            (" ", "Title", "Description"),
            ("R1", " ", "Description"),
            ("R1", "Title", " "),
        ] {
            assert!(RequirementInput::parse(code, title, description, "2").is_err());
        }
    }

    #[test]
    fn rejects_invalid_criticality() {
        for value in ["0", "4", "high", "2.5", "", "-1"] {
            assert!(RequirementInput::parse("R1", "Title", "Description", value).is_err());
        }
    }
}
