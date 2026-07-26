use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Deserialize)]
pub struct AyahResponse {
    pub code: u32,
    pub status: String,
    pub data: AyahDetail,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AyahDetail {
    pub number: u32,
    pub text: String,
    pub surah: SurahInfo,
    #[serde(rename = "numberInSurah")]
    pub number_in_surah: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurahInfo {
    pub number: u32,
    pub name: String,
    pub english_name: String,
    #[serde(rename = "numberOfAyahs")]
    pub number_of_ayahs: u32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SurahResponse {
    pub code: u32,
    pub status: String,
    pub data: SurahData,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurahData {
    pub number: u32,
    pub name: String,
    pub english_name: String,
    #[serde(rename = "numberOfAyahs")]
    pub number_of_ayahs: u32,
    pub ayahs: Vec<AyahInSurah>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AyahInSurah {
    pub number: u32,
    pub text: String,
    #[serde(rename = "numberInSurah")]
    pub number_in_surah: u32,
}

pub struct QuranService {
    pub base_url: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Root {
    pub code: i64,
    pub status: String,
    pub data: Data,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    pub number: i64,
    pub text: String,
    pub edition: Edition,
    pub surah: Surah,
    pub number_in_surah: i64,
    pub juz: i64,
    pub manzil: i64,
    pub page: i64,
    pub ruku: i64,
    pub hizb_quarter: i64,
    pub sajda: bool,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Edition {
    pub identifier: String,
    pub language: String,
    pub name: String,
    pub english_name: String,
    pub format: String,
    #[serde(rename = "type")]
    pub type_field: String,
    pub direction: String,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Surah {
    pub number: i64,
    pub name: String,
    pub english_name: String,
    pub english_name_translation: String,
    pub number_of_ayahs: i64,
    pub revelation_type: String,
}
