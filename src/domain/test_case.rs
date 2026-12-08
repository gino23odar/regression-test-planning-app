#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestStatus {
    NotRun,
    Pass,
    Fail,
    Blocked,
}

impl TestStatus {
    pub fn parse(value: &str) -> Result<Self, &'static str> {
        match value.trim() {
            "not run" => Ok(Self::NotRun),
            "pass" => Ok(Self::Pass),
            "fail" => Ok(Self::Fail),
            "blocked" => Ok(Self::Blocked),
            _ => Err("Status must be not run, pass, fail or blocked."),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotRun => "not run",
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Blocked => "blocked",
        }
    }
}

impl std::fmt::Display for TestStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCase {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub steps: String,
    pub expected_result: String,
    pub status: TestStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCaseInput {
    pub code: String,
    pub title: String,
    pub steps: String,
    pub expected_result: String,
    pub status: TestStatus,
}

impl TestCaseInput {
    pub fn parse(
        code: &str,
        title: &str,
        steps: &str,
        expected_result: &str,
        status: &str,
    ) -> Result<Self, &'static str> {
        let (code, title, steps, expected_result) = (
            code.trim(),
            title.trim(),
            steps.trim(),
            expected_result.trim(),
        );
        if [code, title, steps, expected_result]
            .iter()
            .any(|field| field.is_empty())
        {
            return Err("Code, title, steps and expected result are required.");
        }
        Ok(Self {
            code: code.to_owned(),
            title: title.to_owned(),
            steps: steps.to_owned(),
            expected_result: expected_result.to_owned(),
            status: TestStatus::parse(status)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_valid_fields() {
        let input =
            TestCaseInput::parse(" T1 ", " Payment ", " Enter card ", " Approved ", " pass ")
                .unwrap();
        assert_eq!(input.code, "T1");
        assert_eq!(input.title, "Payment");
        assert_eq!(input.steps, "Enter card");
        assert_eq!(input.expected_result, "Approved");
        assert_eq!(input.status, TestStatus::Pass);
    }

    #[test]
    fn rejects_blank_fields() {
        for (code, title, steps, expected) in [
            (" ", "Title", "Steps", "Expected"),
            ("T1", " ", "Steps", "Expected"),
            ("T1", "Title", " ", "Expected"),
            ("T1", "Title", "Steps", " "),
        ] {
            assert!(TestCaseInput::parse(code, title, steps, expected, "not run").is_err());
        }
    }

    #[test]
    fn validates_all_statuses() {
        for (text, status) in [
            ("not run", TestStatus::NotRun),
            ("pass", TestStatus::Pass),
            ("fail", TestStatus::Fail),
            ("blocked", TestStatus::Blocked),
        ] {
            assert_eq!(TestStatus::parse(text), Ok(status));
            assert_eq!(status.as_str(), text);
        }
        for text in ["", "passed", "unknown", "PASS", "1"] {
            assert!(TestCaseInput::parse("T1", "Title", "Steps", "Expected", text).is_err());
        }
    }
}
