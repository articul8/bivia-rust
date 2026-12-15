use crate::client::{Client, FileUpload};
use crate::error;
use crate::types::{GroundDecision, GroundParams, VideoGroundDecision, VideoGroundParams};

/// Resource for visual grounding endpoints (`POST /ground`).
pub struct GroundingResource<'a> {
    pub(crate) client: &'a Client,
}

impl<'a> GroundingResource<'a> {
    /// `POST /ground` -- Locate objects in images via bounding boxes.
    pub async fn image(&self, params: GroundParams) -> error::Result<GroundDecision> {
        if params.video.is_some() {
            return Err(error::BiviaError::Api {
                status: 400,
                message: "Use grounding().video() or video_with_files() for video grounding instead of grounding().image()".to_string(),
                body: String::new(),
            });
        }
        self.client.post("/ground", &params).await
    }

    /// `POST /ground` with image file attachments via multipart/form-data.
    pub async fn image_with_files(
        &self,
        params: GroundParams,
        files: Vec<FileUpload>,
    ) -> error::Result<GroundDecision> {
        if params.video.is_some() {
            return Err(error::BiviaError::Api {
                status: 400,
                message: "Use grounding().video() or video_with_files() for video grounding instead of grounding().image_with_files()".to_string(),
                body: String::new(),
            });
        }
        self.client.post_multipart("/ground", &params, files).await
    }

    /// `POST /ground` -- Locate objects or events in video.
    pub async fn video(&self, params: VideoGroundParams) -> error::Result<VideoGroundDecision> {
        self.client.post("/ground", &params).await
    }

    /// `POST /ground` with video file attachments via multipart/form-data.
    pub async fn video_with_files(
        &self,
        params: VideoGroundParams,
        files: Vec<FileUpload>,
    ) -> error::Result<VideoGroundDecision> {
        self.client.post_multipart("/ground", &params, files).await
    }
}
