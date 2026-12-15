use crate::client::{Client, FileUpload};
use crate::error;
use crate::types::{AudioAttributeDecision, AudioAttributeParams};

/// Resource for audio attribute classification (`POST /audio/attribute`).
pub struct AudioResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> AudioResource<'a> {
    /// `POST /audio/attribute` -- Classify emotion, recording quality, or sound events of an audio clip.
    pub async fn attribute(
        &self,
        params: AudioAttributeParams,
    ) -> error::Result<AudioAttributeDecision> {
        self.client.post("/audio/attribute", &params).await
    }

    /// `POST /audio/attribute` with an audio file attachment via multipart/form-data.
    pub async fn attribute_with_files(
        &self,
        params: AudioAttributeParams,
        files: Vec<FileUpload>,
    ) -> error::Result<AudioAttributeDecision> {
        self.client
            .post_multipart("/audio/attribute", &params, files)
            .await
    }
}
