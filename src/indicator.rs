use crate::connection::Reading;
use tray_icon::Icon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Clear,
    Working,
    Finished,
    Waiting,
    Offline,
}

impl Mark {
    pub fn icon(self) -> Result<Icon, tray_icon::BadIcon> {
        const SIZE: u32 = 32;
        const MARK_SCALE: f32 = 1.35;
        let center = (SIZE as f32 - 1.0) / 2.0;
        let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let (x, y) = (
                    (x as f32 - center) / MARK_SCALE,
                    (y as f32 - center) / MARK_SCALE,
                );
                let radius = x.hypot(y);
                let ring = 2.0 - (radius - 10.5).abs();
                let (rgb, coverage) = match self {
                    Self::Clear => ([135, 142, 145], ring),
                    Self::Offline => (
                        [135, 142, 145],
                        ring.max(
                            (2.0 - (x + y).abs() / std::f32::consts::SQRT_2).min(11.0 - radius),
                        ),
                    ),
                    Self::Working => ([182, 161, 110], 11.5 - radius),
                    Self::Finished => ([132, 169, 145], 11.5 - radius),
                    Self::Waiting => (
                        [193, 126, 119],
                        5.5 - (x.abs() - 6.0).max(0.0).hypot((y.abs() - 6.0).max(0.0)),
                    ),
                };
                rgba.extend(rgb);
                rgba.push(((coverage * MARK_SCALE).clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
        Icon::from_rgba(rgba, SIZE, SIZE)
    }
}

pub fn presentation(reading: Option<&Reading>) -> (Mark, String) {
    match reading {
        None => (Mark::Offline, "Connecting".into()),
        Some(Err(reason)) => (Mark::Offline, format!("Disconnected. {reason}")),
        Some(Ok(a)) if a.waiting > 0 => (
            Mark::Waiting,
            format!("{} waiting, {} finished", a.waiting, a.finished),
        ),
        Some(Ok(a)) if a.finished > 0 => (Mark::Finished, format!("{} finished", a.finished)),
        Some(Ok(a)) if a.working > 0 => (Mark::Working, format!("{} working", a.working)),
        Some(Ok(_)) => (Mark::Clear, "No agents need attention".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_the_highest_priority_status() {
        for (statuses, mark, tip) in [
            (vec!["idle"], Mark::Clear, "No agents need attention"),
            (vec!["working", "working"], Mark::Working, "2 working"),
            (vec!["working", "done"], Mark::Finished, "1 finished"),
            (
                vec!["done", "working", "blocked"],
                Mark::Waiting,
                "1 waiting, 1 finished",
            ),
        ] {
            let agents: Vec<_> = statuses
                .into_iter()
                .map(|s| serde_json::json!({"agent_status": s}))
                .collect();
            let response = serde_json::json!({"result": {"type": "agent_list", "agents": agents}});
            let reading = tifs::Attention::from_snapshot(response.to_string().as_bytes());
            assert_eq!(presentation(Some(&reading)), (mark, tip.into()));
        }
        assert_eq!(presentation(None), (Mark::Offline, "Connecting".into()));
        assert_eq!(
            presentation(Some(&Err("lost".into()))),
            (Mark::Offline, "Disconnected. lost".into())
        );
    }
}
