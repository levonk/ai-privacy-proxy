use crate::exception::types::{ExceptionMatch, PriorityStrategy};

/// Priority resolver for handling conflicting exceptions
pub struct PriorityResolver;

impl PriorityResolver {
    /// Create a new priority resolver
    pub fn new() -> Self {
        Self
    }

    /// Resolve conflicting matches based on the given strategy
    pub fn resolve(&self, matches: &[ExceptionMatch], strategy: PriorityStrategy) -> Vec<ExceptionMatch> {
        match strategy {
            PriorityStrategy::HighestPriority => self.resolve_highest_priority(matches),
            PriorityStrategy::LowestPriority => self.resolve_lowest_priority(matches),
            PriorityStrategy::FirstMatch => self.resolve_first_match(matches),
            PriorityStrategy::LastMatch => self.resolve_last_match(matches),
        }
    }

    /// Resolve conflicts by keeping matches with the highest priority
    fn resolve_highest_priority(&self, matches: &[ExceptionMatch]) -> Vec<ExceptionMatch> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Group matches by position (overlapping ranges)
        let groups = self.group_overlapping(matches);
        let mut resolved = Vec::new();

        for group in groups {
            // Find the highest priority in this group
            let max_priority = group.iter().map(|m| m.priority).max().unwrap_or(0);
            
            // Keep only matches with the highest priority
            for match_item in group {
                if match_item.priority == max_priority {
                    resolved.push(match_item.clone());
                }
            }
        }

        // Sort by position
        resolved.sort_by(|a, b| a.start.cmp(&b.start));
        resolved
    }

    /// Resolve conflicts by keeping matches with the lowest priority
    fn resolve_lowest_priority(&self, matches: &[ExceptionMatch]) -> Vec<ExceptionMatch> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Group matches by position (overlapping ranges)
        let groups = self.group_overlapping(matches);
        let mut resolved = Vec::new();

        for group in groups {
            // Find the lowest priority in this group
            let min_priority = group.iter().map(|m| m.priority).min().unwrap_or(0);
            
            // Keep only matches with the lowest priority
            for match_item in group {
                if match_item.priority == min_priority {
                    resolved.push(match_item.clone());
                }
            }
        }

        // Sort by position
        resolved.sort_by(|a, b| a.start.cmp(&b.start));
        resolved
    }

    /// Resolve conflicts by keeping the first match in each overlapping group
    fn resolve_first_match(&self, matches: &[ExceptionMatch]) -> Vec<ExceptionMatch> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Sort by start position
        let mut sorted = matches.to_vec();
        sorted.sort_by(|a, b| a.start.cmp(&b.start));

        // Group matches by position (overlapping ranges)
        let groups = self.group_overlapping(&sorted);
        let mut resolved = Vec::new();

        for group in groups {
            // Keep only the first match in the group
            if let Some(first) = group.first() {
                resolved.push(first.clone());
            }
        }

        resolved
    }

    /// Resolve conflicts by keeping the last match in each overlapping group
    fn resolve_last_match(&self, matches: &[ExceptionMatch]) -> Vec<ExceptionMatch> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Sort by start position
        let mut sorted = matches.to_vec();
        sorted.sort_by(|a, b| a.start.cmp(&b.start));

        // Group matches by position (overlapping ranges)
        let groups = self.group_overlapping(&sorted);
        let mut resolved = Vec::new();

        for group in groups {
            // Keep only the last match in the group
            if let Some(last) = group.last() {
                resolved.push(last.clone());
            }
        }

        resolved
    }

    /// Group matches by overlapping positions
    fn group_overlapping(&self, matches: &[ExceptionMatch]) -> Vec<Vec<ExceptionMatch>> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Sort by start position
        let mut sorted = matches.to_vec();
        sorted.sort_by(|a, b| a.start.cmp(&b.start));

        let mut groups = Vec::new();
        let mut current_group = vec![sorted[0].clone()];

        for i in 1..sorted.len() {
            let current = &sorted[i];
            let last_in_group = current_group.last().unwrap();

            // Check if current match overlaps with the group
            if current.start <= last_in_group.end {
                // Overlaps, add to current group
                current_group.push(current.clone());
            } else {
                // No overlap, start a new group
                groups.push(current_group);
                current_group = vec![current.clone()];
            }
        }

        // Add the last group
        if !current_group.is_empty() {
            groups.push(current_group);
        }

        groups
    }

    /// Check if two matches overlap
    fn overlaps(&self, a: &ExceptionMatch, b: &ExceptionMatch) -> bool {
        a.start <= b.end && b.start <= a.end
    }

    /// Merge overlapping matches into a single match
    pub fn merge_overlapping(&self, matches: &[ExceptionMatch]) -> Vec<ExceptionMatch> {
        if matches.is_empty() {
            return Vec::new();
        }

        // Sort by start position
        let mut sorted = matches.to_vec();
        sorted.sort_by(|a, b| a.start.cmp(&b.start));

        let mut merged = Vec::new();
        let mut current = sorted[0].clone();

        for i in 1..sorted.len() {
            let next = &sorted[i];

            if self.overlaps(&current, next) {
                // Merge the matches
                current.end = current.end.max(next.end);
                // Keep the higher priority
                if next.priority > current.priority {
                    current.priority = next.priority;
                    current.exception_id = next.exception_id.clone();
                }
            } else {
                merged.push(current);
                current = next.clone();
            }
        }

        merged.push(current);
        merged
    }
}

impl Default for PriorityResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_match(id: &str, start: usize, end: usize, priority: u32) -> ExceptionMatch {
        ExceptionMatch {
            exception_id: id.to_string(),
            matched_text: "test".to_string(),
            start,
            end,
            priority,
        }
    }

    #[test]
    fn test_resolve_highest_priority() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("low", 0, 5, 1),
            create_match("high", 3, 8, 10),
            create_match("medium", 6, 10, 5),
        ];

        let resolved = resolver.resolve(&matches, PriorityStrategy::HighestPriority);
        
        // Should keep the high priority match
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].exception_id, "high");
    }

    #[test]
    fn test_resolve_lowest_priority() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("low", 0, 5, 1),
            create_match("high", 3, 8, 10),
            create_match("medium", 6, 10, 5),
        ];

        let resolved = resolver.resolve(&matches, PriorityStrategy::LowestPriority);
        
        // Should keep the low priority match
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].exception_id, "low");
    }

    #[test]
    fn test_resolve_first_match() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("first", 0, 5, 1),
            create_match("second", 3, 8, 10),
            create_match("third", 6, 10, 5),
        ];

        let resolved = resolver.resolve(&matches, PriorityStrategy::FirstMatch);
        
        // Should keep the first match
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].exception_id, "first");
    }

    #[test]
    fn test_resolve_last_match() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("first", 0, 5, 1),
            create_match("second", 3, 8, 10),
            create_match("third", 6, 10, 5),
        ];

        let resolved = resolver.resolve(&matches, PriorityStrategy::LastMatch);
        
        // Should keep the last match
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].exception_id, "third");
    }

    #[test]
    fn test_non_overlapping_matches() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("first", 0, 5, 1),
            create_match("second", 10, 15, 10),
            create_match("third", 20, 25, 5),
        ];

        let resolved = resolver.resolve(&matches, PriorityStrategy::HighestPriority);
        
        // All matches should be kept since they don't overlap
        assert_eq!(resolved.len(), 3);
    }

    #[test]
    fn test_merge_overlapping() {
        let resolver = PriorityResolver::new();
        let matches = vec![
            create_match("first", 0, 5, 1),
            create_match("second", 3, 8, 10),
            create_match("third", 6, 10, 5),
        ];

        let merged = resolver.merge_overlapping(&matches);
        
        // Should merge into a single match
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].start, 0);
        assert_eq!(merged[0].end, 10);
        assert_eq!(merged[0].priority, 10); // Highest priority
    }

    #[test]
    fn test_overlaps() {
        let resolver = PriorityResolver::new();
        let match1 = create_match("test1", 0, 5, 1);
        let match2 = create_match("test2", 3, 8, 10);
        let match3 = create_match("test3", 10, 15, 5);

        assert!(resolver.overlaps(&match1, &match2));
        assert!(!resolver.overlaps(&match1, &match3));
        assert!(!resolver.overlaps(&match2, &match3));
    }
}
