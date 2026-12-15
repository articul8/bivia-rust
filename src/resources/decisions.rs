use crate::client::{Client, FileUpload};
use crate::error;
use crate::types::{
    BooleanParams, CategoricalDecision, ChoiceParams, DecideDecision, DecideParams,
    QuestionBatchResponse, ScoreDecision, ScoreParams, SetDecision, SetParams, SpanDecision,
    SpanParams,
};

/// Resource for the six core decision endpoints.
pub struct DecisionsResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> DecisionsResource<'a> {
    /// `POST /boolean` -- Yes/no decision with calibrated probability.
    pub async fn boolean(&self, params: BooleanParams) -> error::Result<CategoricalDecision> {
        self.client.post("/boolean", &params).await
    }

    /// `POST /choice` -- Pick one option from a list.
    pub async fn choice(&self, params: ChoiceParams) -> error::Result<CategoricalDecision> {
        self.client.post("/choice", &params).await
    }

    /// `POST /decide` -- Auto-detect the best decision type.
    pub async fn create(&self, params: DecideParams) -> error::Result<DecideDecision> {
        self.client.post("/decide", &params).await
    }

    /// `POST /score` -- Numeric score on a scale.
    pub async fn score(&self, params: ScoreParams) -> error::Result<ScoreDecision> {
        self.client.post("/score", &params).await
    }

    /// `POST /set` -- Multi-select from a list.
    pub async fn multi_select(&self, params: SetParams) -> error::Result<SetDecision> {
        self.client.post("/set", &params).await
    }

    /// `POST /span` -- Locate text spans in the input.
    pub async fn span(&self, params: SpanParams) -> error::Result<SpanDecision> {
        self.client.post("/span", &params).await
    }

    /// `POST /boolean` with file attachments via multipart/form-data.
    pub async fn boolean_with_files(
        &self,
        params: BooleanParams,
        files: Vec<FileUpload>,
    ) -> error::Result<CategoricalDecision> {
        self.client.post_multipart("/boolean", &params, files).await
    }

    /// `POST /choice` with file attachments via multipart/form-data.
    pub async fn choice_with_files(
        &self,
        params: ChoiceParams,
        files: Vec<FileUpload>,
    ) -> error::Result<CategoricalDecision> {
        self.client.post_multipart("/choice", &params, files).await
    }

    /// `POST /decide` with file attachments via multipart/form-data.
    pub async fn create_with_files(
        &self,
        params: DecideParams,
        files: Vec<FileUpload>,
    ) -> error::Result<DecideDecision> {
        self.client.post_multipart("/decide", &params, files).await
    }

    /// `POST /score` with file attachments via multipart/form-data.
    pub async fn score_with_files(
        &self,
        params: ScoreParams,
        files: Vec<FileUpload>,
    ) -> error::Result<ScoreDecision> {
        self.client.post_multipart("/score", &params, files).await
    }

    /// `POST /set` with file attachments via multipart/form-data.
    pub async fn multi_select_with_files(
        &self,
        params: SetParams,
        files: Vec<FileUpload>,
    ) -> error::Result<SetDecision> {
        self.client.post_multipart("/set", &params, files).await
    }

    /// `POST /span` with file attachments via multipart/form-data.
    pub async fn span_with_files(
        &self,
        params: SpanParams,
        files: Vec<FileUpload>,
    ) -> error::Result<SpanDecision> {
        self.client.post_multipart("/span", &params, files).await
    }

    /// `POST /boolean` with a question array (`QuestionInput::Batch`).
    pub async fn boolean_batch(
        &self,
        params: BooleanParams,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post("/boolean", &params).await
    }

    /// `POST /choice` with a question array (`QuestionInput::Batch`).
    pub async fn choice_batch(
        &self,
        params: ChoiceParams,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post("/choice", &params).await
    }

    /// `POST /decide` with a question array (`QuestionInput::Batch`).
    pub async fn create_batch(
        &self,
        params: DecideParams,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post("/decide", &params).await
    }

    /// `POST /score` with a question array (`QuestionInput::Batch`).
    pub async fn score_batch(&self, params: ScoreParams) -> error::Result<QuestionBatchResponse> {
        self.client.post("/score", &params).await
    }

    /// `POST /set` with a question array (`QuestionInput::Batch`).
    pub async fn multi_select_batch(
        &self,
        params: SetParams,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post("/set", &params).await
    }

    /// `POST /span` with a question array (`QuestionInput::Batch`).
    pub async fn span_batch(&self, params: SpanParams) -> error::Result<QuestionBatchResponse> {
        self.client.post("/span", &params).await
    }

    /// `POST /boolean` with a question array and file attachments.
    pub async fn boolean_batch_with_files(
        &self,
        params: BooleanParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/boolean", &params, files).await
    }

    /// `POST /choice` with a question array and file attachments.
    pub async fn choice_batch_with_files(
        &self,
        params: ChoiceParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/choice", &params, files).await
    }

    /// `POST /decide` with a question array and file attachments.
    pub async fn create_batch_with_files(
        &self,
        params: DecideParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/decide", &params, files).await
    }

    /// `POST /score` with a question array and file attachments.
    pub async fn score_batch_with_files(
        &self,
        params: ScoreParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/score", &params, files).await
    }

    /// `POST /set` with a question array and file attachments.
    pub async fn multi_select_batch_with_files(
        &self,
        params: SetParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/set", &params, files).await
    }

    /// `POST /span` with a question array and file attachments.
    pub async fn span_batch_with_files(
        &self,
        params: SpanParams,
        files: Vec<FileUpload>,
    ) -> error::Result<QuestionBatchResponse> {
        self.client.post_multipart("/span", &params, files).await
    }
}
