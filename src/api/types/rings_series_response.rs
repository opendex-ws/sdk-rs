pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RingsSeriesResponse {
    pub bucket: RingsSeriesResponseBucket,
    pub points: Vec<RingsSeriesPoint>,
}

impl RingsSeriesResponse {
    pub fn builder() -> RingsSeriesResponseBuilder {
        <RingsSeriesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RingsSeriesResponseBuilder {
    bucket: Option<RingsSeriesResponseBucket>,
    points: Option<Vec<RingsSeriesPoint>>,
}

impl RingsSeriesResponseBuilder {
    pub fn bucket(mut self, value: RingsSeriesResponseBucket) -> Self {
        self.bucket = Some(value);
        self
    }

    pub fn points(mut self, value: Vec<RingsSeriesPoint>) -> Self {
        self.points = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RingsSeriesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`bucket`](RingsSeriesResponseBuilder::bucket)
    /// - [`points`](RingsSeriesResponseBuilder::points)
    pub fn build(self) -> Result<RingsSeriesResponse, BuildError> {
        Ok(RingsSeriesResponse {
            bucket: self
                .bucket
                .ok_or_else(|| BuildError::missing_field("bucket"))?,
            points: self
                .points
                .ok_or_else(|| BuildError::missing_field("points"))?,
        })
    }
}
