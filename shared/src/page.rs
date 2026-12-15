use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, total: i64, page: i64, per_page: i64) -> Self {
        let page = page.max(1);
        let per_page = per_page.max(1);
        let total = total.max(0);

        Self {
            items,
            total,
            page,
            per_page,
        }
    }

    pub fn total_pages(&self) -> i64 {
        if self.total == 0 {
            return 0;
        }

        self.total.saturating_add(self.per_page - 1) / self.per_page
    }

    pub fn has_next_page(&self) -> bool {
        self.page < self.total_pages()
    }

    pub fn has_previous_page(&self) -> bool {
        self.page > 1
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_page_correctly() {
        let page = Page::new(vec![10, 20, 30], 30, 1, 10);

        assert_eq!(page.items.len(), 3);
        assert_eq!(page.total, 30);
        assert_eq!(page.page, 1);
        assert_eq!(page.per_page, 10);
    }

    #[test]
    fn calculates_total_pages() {
        let page: Page<i32> = Page::new(vec![], 25, 1, 10);

        assert_eq!(page.total_pages(), 3);
    }

    #[test]
    fn detects_next_page() {
        let page: Page<i32> = Page::new(vec![], 30, 2, 10);

        assert!(page.has_next_page());
        assert!(page.has_previous_page());
    }

    #[test]
    fn detects_empty_results() {
        let page: Page<i32> = Page::new(vec![], 0, 1, 10);

        assert!(page.is_empty());
        assert_eq!(page.total_pages(), 0);
    }
}
