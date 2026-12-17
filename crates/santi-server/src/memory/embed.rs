use serde::Deserialize;

/// D69: an OpenAI-compatible embeddings endpoint (`POST {url}` with `{model, input}`), used
/// only when the operator configured one. Without a provider there are no embeddings and
/// search stays word-based, exactly as before.
pub struct Provider {
    client: reqwest::Client,
    url: String,
    api_key: String,
    model: String,
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
}

impl Provider {
    pub fn new(url: String, api_key: String, model: String) -> Provider {
        Provider {
            client: reqwest::Client::new(),
            url,
            api_key,
            model,
        }
    }

    /// The unit-normalized embedding of one text. Normalizing at write time makes the cosine
    /// similarity a plain dot product in SQL.
    pub async fn embed(&self, text: &str) -> Result<Vec<f32>, reqwest::Error> {
        let response = self
            .client
            .post(&self.url)
            .bearer_auth(&self.api_key)
            .json(&serde_json::json!({ "model": self.model, "input": text }))
            .send()
            .await?
            .error_for_status()?
            .json::<EmbeddingResponse>()
            .await?;
        let embedding = response
            .data
            .into_iter()
            .next()
            .map(|row| row.embedding)
            .unwrap_or_default();
        Ok(normalize(&embedding))
    }
}

/// Scale a vector to unit length; a zero or empty vector stays as it is (its dot products are 0).
pub fn normalize(vector: &[f32]) -> Vec<f32> {
    let length = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if length == 0.0 {
        return vector.to_vec();
    }
    vector.iter().map(|value| value / length).collect()
}

/// Cosine similarity of two unit-normalized vectors. A dimension mismatch (the provider
/// changed models) scores 0, so stale embeddings never win by accident.
pub fn cosine(left: &[f32], right: &[f32]) -> f32 {
    if left.len() != right.len() {
        return 0.0;
    }
    left.iter().zip(right).map(|(a, b)| a * b).sum()
}

/// D69: whether a semantic neighbour joins a search. Absolute similarity scales differ by
/// provider (Titan scores a one-word query's true match near 0.2, OpenAI-style models near
/// 0.8), so alongside the absolute bar a neighbour also joins when it is close to the best
/// hit and the best hit is at least faintly relevant.
pub fn keep_similar(similarity: f32, best: f32) -> bool {
    similarity >= 0.45 || (best >= 0.15 && similarity >= best - 0.05)
}

#[cfg(test)]
mod tests {
    use super::{cosine, keep_similar, normalize};

    #[test]
    fn normalize_scales_to_unit_length() {
        assert_eq!(normalize(&[3.0, 4.0]), vec![0.6, 0.8]);
        assert_eq!(normalize(&[0.0, 0.0]), vec![0.0, 0.0]);
        assert_eq!(normalize(&[]), Vec::<f32>::new());
    }

    #[test]
    fn cosine_of_normalized_vectors_is_the_dot_product() {
        assert!((cosine(&[0.6, 0.8], &[0.6, 0.8]) - 1.0).abs() < 1e-6);
        assert_eq!(cosine(&[1.0, 0.0], &[0.0, 1.0]), 0.0);
        assert_eq!(cosine(&[1.0], &[1.0, 0.0]), 0.0);
    }

    #[test]
    fn keep_similar_adapts_to_the_best_hit() {
        // Strong absolute match always joins.
        assert!(keep_similar(0.9, 0.95));
        // Titan-scale: best hit is faintly relevant, near it joins, far below it does not.
        assert!(keep_similar(0.19, 0.225));
        assert!(!keep_similar(0.05, 0.225));
        // Nothing relevant at all: even the best hit stays out.
        assert!(!keep_similar(0.11, 0.11));
    }
}
