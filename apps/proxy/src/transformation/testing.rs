use crate::detection::entity::PIIEntity;
use crate::detection::types::PIIType;
use crate::transformation::config::TransformationConfig;
use crate::transformation::engine::TransformationEngine;

/// Test case for transformation testing
#[derive(Debug, Clone)]
pub struct TransformationTestCase {
    /// Test name
    pub name: String,
    /// Input text
    pub input: String,
    /// Expected output (can be partial match)
    pub expected: String,
    /// PII entities in the input
    pub entities: Vec<PIIEntity>,
    /// Whether exact match is required
    pub exact_match: bool,
}

impl TransformationTestCase {
    pub fn new(
        name: String,
        input: String,
        expected: String,
        entities: Vec<PIIEntity>,
        exact_match: bool,
    ) -> Self {
        Self {
            name,
            input,
            expected,
            entities,
            exact_match,
        }
    }

    /// Run this test case
    pub fn run(&self, engine: &TransformationEngine) -> TestResult {
        let result = engine.transform_text(&self.input, &self.entities);
        
        match result {
            Ok(transformed) => {
                let passed = if self.exact_match {
                    transformed == self.expected
                } else {
                    transformed.contains(&self.expected)
                };
                
                TestResult {
                    name: self.name.clone(),
                    passed,
                    input: self.input.clone(),
                    expected: self.expected.clone(),
                    actual: transformed,
                    error: None,
                }
            }
            Err(e) => TestResult {
                name: self.name.clone(),
                passed: false,
                input: self.input.clone(),
                expected: self.expected.clone(),
                actual: String::new(),
                error: Some(e),
            },
        }
    }
}

/// Result of running a test case
#[derive(Debug, Clone)]
pub struct TestResult {
    /// Test name
    pub name: String,
    /// Whether the test passed
    pub passed: bool,
    /// Input text
    pub input: String,
    /// Expected output
    pub expected: String,
    /// Actual output
    pub actual: String,
    /// Error if transformation failed
    pub error: Option<String>,
}

/// Test suite for transformations
pub struct TransformationTestSuite {
    test_cases: Vec<TransformationTestCase>,
}

impl Default for TransformationTestSuite {
    fn default() -> Self {
        let mut suite = Self {
            test_cases: Vec::new(),
        };
        
        suite.add_default_tests();
        suite
    }
}

impl TransformationTestSuite {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add default test cases
    fn add_default_tests(&mut self) {
        // Email transformation tests
        self.test_cases.push(TransformationTestCase::new(
            "email_redact_same_length".to_string(),
            "Contact: test@example.com".to_string(),
            "Contact: ****************".to_string(),
            vec![PIIEntity::new(
                PIIType::Email,
                8,
                24,
                0.95,
                "test@example.com".to_string(),
            )],
            true,
        ));

        // Phone transformation tests
        self.test_cases.push(TransformationTestCase::new(
            "phone_mask_first_last".to_string(),
            "Phone: 555-123-4567".to_string(),
            "Phone: 555***4567".to_string(),
            vec![PIIEntity::new(
                PIIType::Phone,
                6,
                18,
                0.95,
                "555-123-4567".to_string(),
            )],
            false,
        ));

        // SSN transformation tests
        self.test_cases.push(TransformationTestCase::new(
            "ssn_redact_fixed".to_string(),
            "SSN: 123-45-6789".to_string(),
            "SSN: ***********".to_string(),
            vec![PIIEntity::new(
                PIIType::SSN,
                4,
                15,
                0.95,
                "123-45-6789".to_string(),
            )],
            true,
        ));

        // Date perturbation tests
        self.test_cases.push(TransformationTestCase::new(
            "date_perturb_preserve_year".to_string(),
            "Date: 2024-06-15".to_string(),
            "Date: 2024".to_string(),
            vec![PIIEntity::new(
                PIIType::Date,
                5,
                15,
                0.95,
                "2024-06-15".to_string(),
            )],
            false,
        ));

        // Multiple entities test
        self.test_cases.push(TransformationTestCase::new(
            "multiple_entities".to_string(),
            "Email: test@example.com Phone: 555-123-4567".to_string(),
            "Email:".to_string(),
            vec![
                PIIEntity::new(
                    PIIType::Email,
                    6,
                    22,
                    0.95,
                    "test@example.com".to_string(),
                ),
                PIIEntity::new(
                    PIIType::Phone,
                    29,
                    41,
                    0.95,
                    "555-123-4567".to_string(),
                ),
            ],
            false,
        ));
    }

    /// Add a custom test case
    pub fn add_test_case(&mut self, test_case: TransformationTestCase) {
        self.test_cases.push(test_case);
    }

    /// Run all test cases
    pub fn run_all(&self, engine: &TransformationEngine) -> Vec<TestResult> {
        self.test_cases
            .iter()
            .map(|test| test.run(engine))
            .collect()
    }

    /// Get the number of test cases
    pub fn len(&self) -> usize {
        self.test_cases.len()
    }

    /// Check if the suite is empty
    pub fn is_empty(&self) -> bool {
        self.test_cases.is_empty()
    }
}

/// Test report generator
pub struct TestReport {
    results: Vec<TestResult>,
}

impl TestReport {
    pub fn new(results: Vec<TestResult>) -> Self {
        Self { results }
    }

    /// Generate a summary report
    pub fn summary(&self) -> String {
        let total = self.results.len();
        let passed = self.results.iter().filter(|r| r.passed).count();
        let failed = total - passed;
        
        let mut report = format!(
            "Test Summary: {}/{} passed ({}%)\n",
            passed,
            total,
            (passed as f64 / total as f64 * 100.0) as u32
        );
        
        if failed > 0 {
            report.push_str(&format!("Failed tests:\n"));
            for result in &self.results {
                if !result.passed {
                    report.push_str(&format!("- {}: {}\n", result.name, 
                        result.error.as_ref().unwrap_or(&format!("Expected: {}, Got: {}", result.expected, result.actual))));
                }
            }
        }
        
        report
    }

    /// Generate a detailed report
    pub fn detailed(&self) -> String {
        let mut report = String::new();
        
        for result in &self.results {
            report.push_str(&format!(
                "Test: {}\n\
                 Status: {}\n\
                 Input: {}\n\
                 Expected: {}\n\
                 Actual: {}\n\
                 Error: {}\n\n",
                result.name,
                if result.passed { "PASSED" } else { "FAILED" },
                result.input,
                result.expected,
                result.actual,
                result.error.as_ref().unwrap_or(&"None".to_string())
            ));
        }
        
        report
    }

    /// Check if all tests passed
    pub fn all_passed(&self) -> bool {
        self.results.iter().all(|r| r.passed)
    }
}

/// Performance benchmark for transformations
pub struct PerformanceBenchmark {
    iterations: usize,
}

impl Default for PerformanceBenchmark {
    fn default() -> Self {
        Self {
            iterations: 1000,
        }
    }
}

impl PerformanceBenchmark {
    pub fn new(iterations: usize) -> Self {
        Self { iterations }
    }

    /// Benchmark a transformation
    pub fn benchmark(
        &self,
        engine: &TransformationEngine,
        text: &str,
        entities: &[PIIEntity],
    ) -> BenchmarkResult {
        use std::time::Instant;
        
        let start = Instant::now();
        
        for _ in 0..self.iterations {
            let _ = engine.transform_text(text, entities);
        }
        
        let duration = start.elapsed();
        let avg_time = duration.as_nanos() as f64 / self.iterations as f64;
        
        BenchmarkResult {
            iterations: self.iterations,
            total_duration: duration,
            avg_time_ns: avg_time,
            throughput: self.iterations as f64 / duration.as_secs_f64(),
        }
    }
}

/// Result of a performance benchmark
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    /// Number of iterations
    pub iterations: usize,
    /// Total duration
    pub total_duration: std::time::Duration,
    /// Average time per iteration (nanoseconds)
    pub avg_time_ns: f64,
    /// Throughput (operations per second)
    pub throughput: f64,
}

impl BenchmarkResult {
    /// Generate a report
    pub fn report(&self) -> String {
        format!(
            "Benchmark Results:\n\
             Iterations: {}\n\
             Total Duration: {:?}\n\
             Avg Time: {:.2} ns\n\
             Throughput: {:.2} ops/sec",
            self.iterations,
            self.total_duration,
            self.avg_time_ns,
            self.throughput
        )
    }
}

/// Transformation validator for testing
pub struct TestingValidator {
    _config: TransformationConfig,
}

impl TestingValidator {
    pub fn new(config: TransformationConfig) -> Self {
        Self { _config: config }
    }

    /// Validate that transformations don't leak PII
    pub fn validate_no_leak(&self, original: &str, transformed: &str) -> bool {
        // Check that transformed text doesn't contain original PII patterns
        let pii_patterns = vec![
            r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Z|a-z]{2,}\b", // Email
            r"\b\d{3}[-.\s]?\d{3}[-.\s]?\d{4}\b", // Phone
            r"\b\d{3}[-.\s]?\d{2}[-.\s]?\d{4}\b", // SSN
            r"\b\d{4}[-\s]?\d{4}[-\s]?\d{4}[-\s]?\d{4}\b", // Credit card
        ];
        
        for pattern in pii_patterns {
            if let Ok(re) = regex::Regex::new(pattern) {
                if let Some(original_match) = re.find(original) {
                    if re.find(transformed).is_some() {
                        // Check if the same match appears in transformed
                        if transformed.contains(original_match.as_str()) {
                            return false;
                        }
                    }
                }
            }
        }
        
        true
    }

    /// Validate that transformations preserve structure
    pub fn validate_structure(&self, original: &str, transformed: &str) -> bool {
        // Check that length is reasonable (not more than 10x original)
        if transformed.len() > original.len() * 10 {
            return false;
        }
        
        // Check that transformed text is not empty when original is not
        if !original.is_empty() && transformed.is_empty() {
            return false;
        }
        
        true
    }

    /// Validate UTF-8 integrity
    pub fn validate_utf8(&self, text: &str) -> bool {
        std::str::from_utf8(text.as_bytes()).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transformation_test_suite_default() {
        let suite = TransformationTestSuite::new();
        assert!(!suite.is_empty());
        assert!(suite.len() > 0);
    }

    #[test]
    fn test_transformation_test_case_run() {
        let engine = TransformationEngine::with_default_config();
        let test_case = TransformationTestCase::new(
            "test".to_string(),
            "test@example.com".to_string(),
            "test@example.com".to_string(), // Expected to be transformed differently
            vec![PIIEntity::new(
                PIIType::Email,
                0,
                16,
                0.95,
                "test@example.com".to_string(),
            )],
            false, // Not exact match
        );
        
        let result = test_case.run(&engine);
        // The test should run without error, regardless of whether it passes
        assert!(result.actual.len() > 0);
    }

    #[test]
    fn test_test_report_summary() {
        let results = vec![
            TestResult {
                name: "test1".to_string(),
                passed: true,
                input: "input".to_string(),
                expected: "expected".to_string(),
                actual: "expected".to_string(),
                error: None,
            },
            TestResult {
                name: "test2".to_string(),
                passed: false,
                input: "input".to_string(),
                expected: "expected".to_string(),
                actual: "actual".to_string(),
                error: Some("error".to_string()),
            },
        ];
        
        let report = TestReport::new(results);
        let summary = report.summary();
        assert!(summary.contains("1/2"));
        assert!(summary.contains("Failed tests"));
    }

    #[test]
    fn test_performance_benchmark() {
        let engine = TransformationEngine::with_default_config();
        let benchmark = PerformanceBenchmark::new(100);
        
        let result = benchmark.benchmark(
            &engine,
            "test@example.com",
            &[PIIEntity::new(
                PIIType::Email,
                0,
                16,
                0.95,
                "test@example.com".to_string(),
            )],
        );
        
        assert_eq!(result.iterations, 100);
        assert!(result.throughput > 0.0);
    }

    #[test]
    fn test_transformation_validator_no_leak() {
        let config = TransformationConfig::default();
        let validator = TestingValidator::new(config);
        
        // Test that redacted text doesn't leak original
        let result = validator.validate_no_leak("test@example.com", "****************");
        assert!(result);
    }

    #[test]
    fn test_transformation_validator_structure() {
        let config = TransformationConfig::default();
        let validator = TestingValidator::new(config);
        
        let result = validator.validate_structure("test", "test");
        assert!(result);
        
        let result = validator.validate_structure("test", "");
        assert!(!result);
    }

    #[test]
    fn test_transformation_validator_utf8() {
        let config = TransformationConfig::default();
        let validator = TestingValidator::new(config);
        
        let result = validator.validate_utf8("test");
        assert!(result);
    }
}
