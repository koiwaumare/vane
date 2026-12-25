use std::collections::BTreeSet;

use crate::model::Tab;
use crate::url_util::is_vane_url;

pub fn suspend_idle_tabs(
    tabs: &mut [Tab],
    protected_ids: &BTreeSet<u64>,
    current_secs: u64,
    idle_threshold_secs: u64,
) -> Vec<u64> {
    let mut suspended = Vec::new();
    for tab in tabs {
        if tab.suspended || protected_ids.contains(&tab.id) || is_vane_url(&tab.url) {
            continue;
        }
        if current_secs.saturating_sub(tab.last_active_secs) >= idle_threshold_secs {
            tab.suspended = true;
            suspended.push(tab.id);
        }
    }
    suspended
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suspends_only_idle_unprotected_web_tabs() {
        let mut t1 = Tab::new(1, "https://a.example/".to_string());
        t1.last_active_secs = 100;
        let mut t2 = Tab::new(2, "https://b.example/".to_string());
        t2.last_active_secs = 100;
        let mut t3 = Tab::new(3, "vane://newtab".to_string());
        t3.last_active_secs = 0;

        let mut tabs = vec![t1, t2, t3];
        let protected = BTreeSet::from([1u64]);
        let suspended = suspend_idle_tabs(&mut tabs, &protected, 500, 300);
        assert_eq!(suspended, vec![2]);
        assert!(!tabs[0].suspended);
        assert!(tabs[1].suspended);
        assert!(!tabs[2].suspended);
    }
}
