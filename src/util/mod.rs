pub struct DurationUtil {}

impl DurationUtil {
    pub fn format(total_secs: u64) -> String {
        let days = total_secs / 86400;
        let hours = (total_secs % 86400) / 3600;
        let minutes = (total_secs % 3600) / 60;
        let seconds = total_secs % 60;
        if days > 0 {
            format!("{}d {:02}h {:02}m {:02}s", days, hours, minutes, seconds)
        } else if hours > 0 {
            format!("{:02}h {:02}m {:02}s", hours, minutes, seconds)
        } else {
            format!("{:02}m {:02}s", minutes, seconds)
        }
    }
}
