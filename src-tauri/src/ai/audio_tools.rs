use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioTransformMode {
    Enhance,
    VoiceChange,
    Duet,
    Music,
}

impl AudioTransformMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Enhance => "enhance",
            Self::VoiceChange => "voice_change",
            Self::Duet => "duet",
            Self::Music => "music",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTransformInput {
    pub mode: AudioTransformMode,
    pub input_path: Option<String>,
    pub prompt: Option<String>,
    pub style: Option<String>,
    pub semitones: Option<i32>,
    pub duration_sec: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTransformResult {
    pub path: String,
    pub filename: String,
}

pub fn transform(
    input: &AudioTransformInput,
    output_dir: &Path,
) -> AppResult<AudioTransformResult> {
    ensure_ffmpeg()?;
    std::fs::create_dir_all(output_dir)?;

    let filename = format!("{}_{}.wav", input.mode.as_str(), Uuid::new_v4().simple());
    let output = output_dir.join(&filename);
    let args = match input.mode {
        AudioTransformMode::Enhance => enhance_args(input, &output)?,
        AudioTransformMode::VoiceChange => voice_change_args(input, &output)?,
        AudioTransformMode::Duet => duet_args(input, &output)?,
        AudioTransformMode::Music => music_args(input, &output),
    };

    run_ffmpeg(&args)?;

    Ok(AudioTransformResult {
        path: output.to_string_lossy().into_owned(),
        filename,
    })
}

fn ensure_ffmpeg() -> AppResult<()> {
    let status = Command::new("ffmpeg")
        .arg("-version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| AppError::Unsupported(format!("ffmpeg indisponible : {error}")))?;

    if !status.success() {
        return Err(AppError::Unsupported("ffmpeg indisponible".to_string()));
    }
    Ok(())
}

fn run_ffmpeg(args: &[String]) -> AppResult<()> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .map_err(|error| AppError::Engine(format!("ffmpeg : {error}")))?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let detail: String = stderr.trim().chars().take(800).collect();
    Err(AppError::Engine(if detail.is_empty() {
        "échec ffmpeg".to_string()
    } else {
        format!("ffmpeg : {detail}")
    }))
}

fn require_input(input: &AudioTransformInput) -> AppResult<&str> {
    let path = input
        .input_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::Validation("chemin audio requis".to_string()))?;

    if !Path::new(path).is_file() {
        return Err(AppError::NotFound(format!(
            "fichier audio introuvable : {path}"
        )));
    }
    Ok(path)
}

fn enhance_args(input: &AudioTransformInput, output: &Path) -> AppResult<Vec<String>> {
    let source = require_input(input)?;
    Ok(vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        source.into(),
        "-af".into(),
        "highpass=f=80,lowpass=f=12000,afftdn=nf=-25,loudnorm=I=-16:TP=-1.5:LRA=11".into(),
        "-c:a".into(),
        "pcm_s16le".into(),
        output.to_string_lossy().into_owned(),
    ])
}

fn voice_change_args(input: &AudioTransformInput, output: &Path) -> AppResult<Vec<String>> {
    let source = require_input(input)?;
    let filter = match input.style.as_deref().unwrap_or("higher") {
        "deeper" => "asetrate=44100*0.78,aresample=44100,loudnorm=I=-16:TP=-1.5:LRA=11".to_string(),
        "robot" => {
            "aecho=0.8:0.88:60:0.4,equalizer=f=1000:t=q:w=2:g=6,loudnorm=I=-16:TP=-1.5:LRA=11"
                .to_string()
        }
        _ => "asetrate=44100*1.35,aresample=44100,loudnorm=I=-16:TP=-1.5:LRA=11".to_string(),
    };

    Ok(vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        source.into(),
        "-af".into(),
        filter,
        "-ar".into(),
        "44100".into(),
        "-c:a".into(),
        "pcm_s16le".into(),
        output.to_string_lossy().into_owned(),
    ])
}

fn duet_args(input: &AudioTransformInput, output: &Path) -> AppResult<Vec<String>> {
    let source = require_input(input)?;
    let semitones = input.semitones.unwrap_or(7).clamp(-12, 12);
    let ratio = 2.0_f64.powf(semitones as f64 / 12.0);
    let filter = format!(
        "[0:a]asplit=2[base][shift];[shift]asetrate=44100*{ratio:.6},aresample=44100,volume=0.7[harmony];[base][harmony]amix=inputs=2:duration=first,loudnorm=I=-16:TP=-1.5:LRA=11"
    );

    Ok(vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        source.into(),
        "-filter_complex".into(),
        filter,
        "-ar".into(),
        "44100".into(),
        "-c:a".into(),
        "pcm_s16le".into(),
        output.to_string_lossy().into_owned(),
    ])
}

fn music_args(input: &AudioTransformInput, output: &Path) -> Vec<String> {
    let duration = input.duration_sec.unwrap_or(20).clamp(5, 120);
    let prompt = input.prompt.as_deref().unwrap_or("");
    let seed = hash_seed(prompt);
    let root = 220.0 * 2.0_f64.powf((seed % 12) as f64 / 12.0);
    let dark = matches!(input.style.as_deref(), Some("dark")) || seed % 3 == 0;
    let third = 2.0_f64.powf(if dark { 3.0 } else { 4.0 } / 12.0);
    let fifth = 2.0_f64.powf(7.0 / 12.0);
    let frequencies = [root, root * third, root * fifth, root * 2.0];
    let bpm = 70 + (seed % 70) as u32;
    let tremolo = bpm as f64 / 120.0;
    let fade_start = duration.saturating_sub(2);

    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
    ];

    for frequency in frequencies {
        args.push("-f".into());
        args.push("lavfi".into());
        args.push("-i".into());
        args.push(format!(
            "sine=frequency={frequency:.2}:duration={duration}:sample_rate=44100"
        ));
    }

    let filter = format!(
        "[0][1][2][3]amix=inputs=4:duration=longest,volume=0.28,tremolo=f={tremolo:.2}:d=0.25,afade=t=in:st=0:d=1,afade=t=out:st={fade_start}:d=2"
    );
    args.push("-filter_complex".into());
    args.push(filter);
    args.push("-c:a".into());
    args.push("pcm_s16le".into());
    args.push(output.to_string_lossy().into_owned());
    args
}

fn hash_seed(value: &str) -> u64 {
    let mut hash = 0xcbf29ce4_8422_2325u64;
    for byte in value.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn ratio_for_semitones(semitones: i32) -> f64 {
    2.0_f64.powf(semitones.clamp(-12, 12) as f64 / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modes() {
        let input: AudioTransformInput =
            serde_json::from_str(r#"{"mode":"voice_change"}"#).unwrap();
        assert_eq!(input.mode, AudioTransformMode::VoiceChange);
        let input: AudioTransformInput = serde_json::from_str(r#"{"mode":"enhance"}"#).unwrap();
        assert_eq!(input.mode, AudioTransformMode::Enhance);
    }

    #[test]
    fn clamps_processing_options() {
        let input = AudioTransformInput {
            mode: AudioTransformMode::Music,
            input_path: None,
            prompt: Some("calme".into()),
            style: None,
            semitones: Some(24),
            duration_sec: Some(500),
        };
        let args = music_args(&input, Path::new("/tmp/out.wav"));
        assert!(args.iter().any(|arg| arg.contains("duration=120")));
        assert!((ratio_for_semitones(24) - ratio_for_semitones(12)).abs() < f64::EPSILON);
    }

    #[test]
    fn requires_existing_input() {
        let input = AudioTransformInput {
            mode: AudioTransformMode::Enhance,
            input_path: Some("/introuvable/audio.wav".into()),
            prompt: None,
            style: None,
            semitones: None,
            duration_sec: None,
        };
        assert!(enhance_args(&input, Path::new("/tmp/out.wav")).is_err());
    }
}
