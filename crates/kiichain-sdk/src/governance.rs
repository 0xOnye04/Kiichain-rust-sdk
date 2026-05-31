use crate::client::rest::RestClient;
use crate::Result;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Clone)]
pub struct Governance {
    rest: RestClient,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: Option<String>,
    pub proposal_id: Option<String>,
    pub messages: Option<Vec<serde_json::Value>>,
    pub status: String,
    pub metadata: Option<String>,
    pub title: Option<String>,
    pub summary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalsResponse {
    pub proposals: Vec<Proposal>,
    pub pagination: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoteOption {
    Yes,
    Abstain,
    No,
    NoWithVeto,
}

impl VoteOption {
    pub fn as_cosmos(self) -> &'static str {
        match self {
            Self::Yes => "VOTE_OPTION_YES",
            Self::Abstain => "VOTE_OPTION_ABSTAIN",
            Self::No => "VOTE_OPTION_NO",
            Self::NoWithVeto => "VOTE_OPTION_NO_WITH_VETO",
        }
    }
}

impl Governance {
    pub fn new(rest: RestClient) -> Self {
        Self { rest }
    }

    pub async fn proposals(&self) -> Result<Vec<Proposal>> {
        let response: ProposalsResponse = self.rest.get("/cosmos/gov/v1/proposals").await?;
        Ok(response.proposals)
    }

    pub async fn proposal(&self, id: u64) -> Result<Proposal> {
        #[derive(Deserialize)]
        struct Response {
            proposal: Proposal,
        }
        let response: Response = self.rest.get(&format!("/cosmos/gov/v1/proposals/{id}")).await?;
        Ok(response.proposal)
    }

    pub fn vote_msg(proposal_id: u64, voter: impl Into<String>, option: VoteOption) -> serde_json::Value {
        json!({
            "@type": "/cosmos.gov.v1.MsgVote",
            "proposal_id": proposal_id.to_string(),
            "voter": voter.into(),
            "option": option.as_cosmos()
        })
    }
}

