use notify_rust::error::Result as NotifyResult;
use notify_rust::{Hint, Notification, NotificationHandle, Timeout};

pub fn action_notification(msg: &str, icon: &str, notification_timeout: u32) -> NotifyResult<NotificationHandle> {
    eprintln!("sending notification: {}", msg);
    let timeout = if notification_timeout == 0 {
        Timeout::Never
    } else {
        Timeout::Milliseconds(notification_timeout)
    };
    
    Notification::new()
        .hint(Hint::Transient(true))
        .hint(Hint::Category("device".into()))
        .timeout(timeout)
        .summary("Surface Dial")
        .body(msg)
        .icon(icon)
        .show()
}
