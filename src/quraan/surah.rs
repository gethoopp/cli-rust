
use crate::models::surah_models::{AyahResponse, SurahResponse};
pub use crate::models::surah_models::QuranService;

impl Default for QuranService {
    fn default() -> Self {
        Self::new()
    }
}

impl QuranService {
    pub fn new() -> Self {
        Self {
            base_url: "https://api.alquran.cloud/v1".to_string(),
        }
    }

    pub async fn get_surah(&self, surah: u32) -> Result<SurahResponse, reqwest::Error> {
        let url = format!("{}/surah/{}", self.base_url, surah);
        let response = reqwest::get(&url).await?.json::<SurahResponse>().await?;
        Ok(response)
    }

    pub async fn get_ayah(&self, surah: u32, ayah: u32) -> Result<AyahResponse, reqwest::Error> {
        let url = format!("{}/ayah/{}:{}", self.base_url, surah, ayah);
        let response = reqwest::get(&url).await?.json::<AyahResponse>().await?;
        Ok(response)
    }

    pub async fn get_ayah_details(&self, surah: u32, ayah: u32, tafsir: &str) -> Result<AyahResponse, reqwest::Error> {
        let url: String = format!("{}/ayah/{}:{}/{}", self.base_url, surah, ayah, tafsir);
        let response = reqwest::get(&url).await?.json::<AyahResponse>().await?;
        Ok(response)
    }


    pub async fn get_details(&self, surah: u32, ayah: u32) -> Result<AyahResponse, reqwest::Error> {
        self.get_ayah(surah, ayah).await
    }
}
