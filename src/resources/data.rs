use crate::client::{Client, FileUpload};
use crate::error;
use crate::types::{DataDecision, DataDecisionParams};

/// Resource for the data-science decision endpoint (`POST /ds`).
pub struct DataResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> DataResource<'a> {
    /// `POST /ds` -- Decision or analysis over raw numeric signals.
    pub async fn decide(&self, params: DataDecisionParams) -> error::Result<DataDecision> {
        self.client.post("/ds", &params).await
    }

    /// `POST /ds` with file attachments (`signal`, `image`, `audio`, `document`) via multipart/form-data.
    pub async fn decide_with_files(
        &self,
        params: DataDecisionParams,
        files: Vec<FileUpload>,
    ) -> error::Result<DataDecision> {
        self.client.post_multipart("/ds", &params, files).await
    }
}
