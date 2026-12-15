use crate::client::{Client, FileUpload};
use crate::error;
use crate::types::{BatchParams, BatchResponse};

/// Resource for the batch decision endpoint (`POST /v1/systemone`).
pub struct BatchResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> BatchResource<'a> {
    /// `POST /v1/systemone` -- Multiple typed questions in one JSON request.
    pub async fn create(&self, params: BatchParams) -> error::Result<BatchResponse> {
        self.client.post("/v1/systemone", &params).await
    }

    /// `POST /v1/systemone` does not support multipart uploads; use [`Self::create`] with
    /// `assets` or base64 references instead.
    #[deprecated(
        since = "1.1.0",
        note = "POST /v1/systemone is JSON-only and does not support multipart uploads; use create() with assets or base64 refs instead"
    )]
    pub async fn create_with_files(
        &self,
        params: BatchParams,
        files: Vec<FileUpload>,
    ) -> error::Result<BatchResponse> {
        self.client
            .post_multipart("/v1/systemone", &params, files)
            .await
    }
}
