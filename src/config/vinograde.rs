use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct VinoGrade {
    /// The public frontend that QR codes and links point to.
    #[env("FRONTEND_URL", default = "http://localhost:5173")]
    pub frontend_url: String,

    /// How many hours after an event is completed its wines may still be reviewed.
    #[env("REVIEW_WINDOW_HOURS", default = 24)]
    pub review_window_hours: i64,
}

impl VinoGrade {
    pub fn current() -> Self {
        laravel::config().section::<VinoGrade>().clone()
    }

    pub fn frontend_link(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.frontend_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }
}
