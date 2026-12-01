use serde::Deserialize;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Attention {
    pub finished: usize,
    pub waiting: usize,
    pub working: usize,
}

impl Attention {
    pub fn from_snapshot(bytes: &[u8]) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Agent {
            agent_status: Status,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Status {
            Done,
            Blocked,
            Working,
            Idle,
            Unknown,
        }
        #[derive(Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        enum Snapshot {
            AgentList { agents: Vec<Agent> },
        }
        #[derive(Deserialize)]
        struct Failure {
            message: String,
        }
        #[derive(Deserialize)]
        struct Response {
            result: Option<Snapshot>,
            error: Option<Failure>,
        }

        let response: Response = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if let Some(error) = response.error {
            return Err(error.message);
        }
        let Snapshot::AgentList { agents } = response.result.ok_or("Missing Herdr agent list")?;
        let mut attention = Self::default();
        for agent in agents {
            match agent.agent_status {
                Status::Done => attention.finished += 1,
                Status::Blocked => attention.waiting += 1,
                Status::Working => attention.working += 1,
                Status::Idle | Status::Unknown => (),
            }
        }
        Ok(attention)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_current_handoffs_requests_and_work() {
        let response = br#"{"result":{"type":"agent_list","agents":[{"agent_status":"done"},{"agent_status":"blocked"},{"agent_status":"working"},{"agent_status":"idle","completion_seq":913}]}}"#;
        assert_eq!(
            Attention::from_snapshot(response),
            Ok(Attention {
                finished: 1,
                waiting: 1,
                working: 1
            })
        );
    }

    #[test]
    fn distinguish_empty_snapshots_from_failed_reads() {
        assert_eq!(
            Attention::from_snapshot(br#"{"result":{"type":"agent_list","agents":[]}}"#),
            Ok(Attention::default())
        );
        for invalid in [
            "",
            "{}",
            r#"{"error":{"message":"socket unavailable"}}"#,
            r#"{"result":{"type":"agent_list","agents":[{}]}}"#,
        ] {
            assert!(Attention::from_snapshot(invalid.as_bytes()).is_err());
        }
    }
}
