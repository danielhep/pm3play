//! OpenTripPlanner API client.
//!
//! This module handles communication with the OTP GraphQL API.

use crate::graphql::{StopDeparturesQuery, StopVariables};
use cynic::QueryBuilder;

/// Client for the OpenTripPlanner GraphQL API
pub struct OtpClient {
    agent: ureq::Agent,
    api_url: String,
}

/// Error types for OTP API calls
#[derive(Debug)]
pub enum OtpError {
    /// HTTP request failed
    Http(String),
    /// Failed to parse response
    Parse(String),
    /// GraphQL errors in response
    GraphQL(Vec<String>),
    /// No data returned
    NoData,
}

impl std::fmt::Display for OtpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OtpError::Http(e) => write!(f, "HTTP error: {}", e),
            OtpError::Parse(e) => write!(f, "Parse error: {}", e),
            OtpError::GraphQL(errors) => write!(f, "GraphQL errors: {}", errors.join(", ")),
            OtpError::NoData => write!(f, "No data in response"),
        }
    }
}

impl std::error::Error for OtpError {}

impl OtpClient {
    /// Create a new OTP client
    pub fn new(api_url: String) -> Self {
        let agent = ureq::Agent::new();
        Self { agent, api_url }
    }

    /// Fetch departures for a stop
    pub fn fetch_departures(
        &self,
        stop_id: &str,
        num_departures: i32,
    ) -> Result<StopDeparturesQuery, OtpError> {
        let operation = StopDeparturesQuery::build(StopVariables {
            stop_id: stop_id.to_string(),
            number_of_departures: num_departures,
        });

        // Send the GraphQL request
        let response = self
            .agent
            .post(&self.api_url)
            .set("Content-Type", "application/json")
            .send_json(&operation)
            .map_err(|e| OtpError::Http(e.to_string()))?;

        // Parse the response
        let graphql_response: cynic::GraphQlResponse<StopDeparturesQuery> = response
            .into_json()
            .map_err(|e| OtpError::Parse(e.to_string()))?;

        // Check for GraphQL errors
        if let Some(errors) = graphql_response.errors {
            if !errors.is_empty() {
                let error_messages: Vec<String> =
                    errors.iter().map(|e| e.message.clone()).collect();
                return Err(OtpError::GraphQL(error_messages));
            }
        }

        // Return the data
        graphql_response.data.ok_or(OtpError::NoData)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client =
            OtpClient::new("https://example.com/otp/routers/default/index/graphql".to_string());
        assert_eq!(
            client.api_url,
            "https://example.com/otp/routers/default/index/graphql"
        );
    }
}
